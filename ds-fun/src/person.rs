

//
// Data model, stored in the session
//

use askama::Template;
use axum::response::IntoResponse;
use axum::Router;
use axum::routing::{get, patch};
use axum::extract::Path;
use datastar::axum::ReadSignals;
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use axum::http::HeaderMap;
use crate::{AppState, TAB_SIGNAL, HomeTemplate, Tab, is_datastar};
use crate::person_details;
use ds_askama::attributes::DatastarTemplate;
use ds_askama::sse::{SseEvent, sse_stream_events};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Persons {
    pub persons: Vec<PersonData>,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct PersonData {
    #[serde(default)]
    pub id: String,
    pub firstname: String,
    pub lastname: String,
}

impl PersonData {
    pub fn new(firstname: String, lastname: String) -> Self {
        Self { id: Uuid::new_v4().to_string(), firstname, lastname }
    }
}

pub fn some_persons() -> Persons {
    Persons { persons: vec!(PersonData::new("John".to_string(), "Doe".to_string()),
                            PersonData::new("Kurt".to_string(), "Eller".to_string())) }
}

//
// Helper functions: session access and person lookup
//

async fn load_persons(session: &Session) -> Persons {
    session
        .get::<Persons>("persons")
        .await
        .unwrap_or(Some(some_persons()))
        .unwrap_or_else(|| some_persons())
}

fn find_person<'a>(persons: &'a Persons, id: &str) -> Option<&'a PersonData> {
    persons.persons.iter().find(|p| p.id == id)
}

fn find_person_mut<'a>(persons: &'a mut Persons, id: &str) -> Option<&'a mut PersonData> {
    persons.persons.iter_mut().find(|p| p.id == id)
}

//
// Templates
//

#[derive(Template)]
#[template(path = "person/persons.html")]
pub struct PersonsTemplate {
    persons: Persons,
    new_person: Option<PersonData>,
    edit_person_id: Option<String>,
}

impl DatastarTemplate for PersonsTemplate {}

#[derive(Template)]
#[template(path = "person/person.html")]
struct PersonTemplate {
    person_data: PersonData,
}


#[derive(Template)]
#[template(path = "person/person_edit.html")]
struct PersonEditTemplate {
    person_data: PersonData,
}

//
// Endpoints
//

pub fn person_router() -> Router<AppState> {
    Router::new()
        .route("/persons", get(persons))
        .route("/add", get(person_add))
        .route("/{id}/edit", get(person_edit))
        // Nested details router for each person (placed below the edit route)
        .nest("/{id}/details", person_details::router())
        .route("/{id}/cancel", get(person_cancel))
        .route("/{id}/save", patch(person_save))
}

#[derive(Deserialize, Clone, Debug)]
pub struct PersonSignals {
    pub firstname: String,
    pub lastname: String,
}

pub async fn persons(headers: HeaderMap, session: Session) -> impl IntoResponse {
    let persons = load_persons(&session).await;
    let template = PersonsTemplate { persons, new_person: None, edit_person_id: None };

    if is_datastar(&headers) {
        let events = vec!(
            SseEvent::element("content".to_string(), template.render().unwrap()),
            SseEvent::signal(TAB_SIGNAL.signal(Tab::Persons))
        );
        sse_stream_events(events).into_response()
    } else {
        HomeTemplate { tab: Tab::Persons, content: template }.into_response()
    }
}

async fn person_edit(Path(id): Path<String>, session: Session) -> impl IntoResponse {
    println!("person_edit: id={}", id);
    let persons = load_persons(&session).await;

    // Always re-render the full list; optionally indicate which id is being edited
    let editing = if find_person(&persons, &id).is_some() { Some(id) } else { None };
    let template = PersonsTemplate { persons, new_person: None, edit_person_id: editing };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

async fn person_save(
    Path(id): Path<String>,
    session: Session,
    ReadSignals(name_signals): ReadSignals<PersonSignals>,
) -> impl IntoResponse {
    println!("person_save: id={}", id);

    // Load persons from session
    let mut persons = load_persons(&session).await;

    // Take ownership of submitted values once
    let firstname = name_signals.firstname;
    let lastname = name_signals.lastname;

    // Find and update the matching person (avoid borrow conflicts by limiting scope)
    let mut updated = false;
    if let Some(p) = find_person_mut(&mut persons, &id) {
        // Clone into the existing record so we can still use owned values for create path if needed
        p.firstname = firstname.clone();
        p.lastname = lastname.clone();
        updated = true;
    }

    if !updated {
        // Treat as create: push a new person with the given id
        let new_person = PersonData { id: id.clone(), firstname, lastname };
        persons.persons.push(new_person);
    }

    // Persist updated list (both edit and create cases)
    session.insert("persons", &persons).await.unwrap();

    // Re-render full list
    let template = PersonsTemplate { persons, new_person: None, edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

async fn person_cancel(
    Path(id): Path<String>,
    session: Session,
) -> impl IntoResponse {
    println!("person_cancel: id={}", id);

    let persons = load_persons(&session).await;
    let template = PersonsTemplate { persons, new_person: None, edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

// -- Add new person flow --

async fn person_add(session: Session) -> impl IntoResponse {
    // Load current persons or defaults
    let persons = load_persons(&session).await;

    // Create a placeholder new person with a fresh UUID and empty names
    let new_person = PersonData { id: Uuid::new_v4().to_string(), firstname: String::new(), lastname: String::new() };

    // Re-render the persons list with a blank edit row at the bottom
    let template = PersonsTemplate { persons, new_person: Some(new_person), edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

// Note: No separate create/cancel_new handlers are needed. The standard
// save/cancel handlers are used for both existing and newly added rows.


