use tracing::info;


//
// Data model, stored in the session
//

use askama::Template;
use axum::response::IntoResponse;
use axum::Router;
use axum::routing::{get, patch};
use axum::extract::{Path, State};
use datastar::axum::ReadSignals;
use serde::Deserialize;
use axum::http::HeaderMap;
use crate::{AppState, TAB_SIGNAL, HomeTemplate, Tab, is_datastar, PersonData};
use crate::{person_details, repo};
use ds_askama::attributes::DatastarTemplate;
use ds_askama::sse::{SseEvent, sse_stream_events};
use uuid::Uuid;


//
// Templates
//

#[derive(Template)]
#[template(path = "person/persons.html")]
pub struct PersonsTemplate {
    persons: Vec<PersonTemplate>,
    new_person: Option<PersonEditTemplate>,
    edit_person_id: Option<String>,
}

impl DatastarTemplate for PersonsTemplate {}

#[derive(Template)]
#[template(path = "person/person.html")]
struct PersonTemplate {
    id: String,
    person_data: PersonData,
}
impl From<PersonData> for PersonTemplate {
    fn from(p: PersonData) -> Self {
        Self { id: p.id.clone(), person_data: p }
    }
}

#[derive(Template)]
#[template(path = "person/person_edit.html")]
struct PersonEditTemplate {
    id: String,
    person_data: PersonData,
}
impl From<PersonData> for PersonEditTemplate {
    fn from(p: PersonData) -> Self {
        Self { id: p.id.clone(), person_data: p }
    }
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

pub async fn persons(headers: HeaderMap, State(state): State<AppState>) -> impl IntoResponse {
    info!("Handling persons request");
    let persons = state.persons.read().unwrap().clone();
    let persons = persons.into_iter().map(|p| p.into()).collect();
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

async fn person_edit(Path(id): Path<String>, State(state): State<AppState>) -> impl IntoResponse {
    info!(id = %id, "Handling person_edit request");
    let persons = state.persons.read().unwrap();

    let events = match persons.iter().find(|p| p.id.eq(&id)) {
        Some(person_details) => {
            let template = PersonEditTemplate { id: id.clone(), person_data: person_details.clone() };
            vec!(
                SseEvent::element(template.id.clone(), template.render().unwrap()),
                SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
            )
        },
        None => {
            vec!(
                SseEvent::signal(crate::ERROR_SIGNAL.signal("Not found"))
            )
        }
    };
    sse_stream_events(events)
}

async fn person_save(
    Path(id): Path<String>,
    State(state): State<AppState>,
    ReadSignals(name_signals): ReadSignals<PersonSignals>,
) -> impl IntoResponse {
    info!(id = %id, "Handling person_save request");
    println!("person_save: id={}", id);

    let firstname = name_signals.firstname;
    let lastname = name_signals.lastname;

    let mut persons = state.persons.write().unwrap();

    let mut updated = false;
    if let Some(p) = repo::find_person_mut(&mut persons, &id) {
        p.firstname = firstname.clone();
        p.lastname = lastname.clone();
        updated = true;
    }

    if !updated {
        let new_person = PersonData { id: id.clone(), firstname, lastname };
        persons.push(new_person);
    }

    let persons = persons.clone().into_iter().map(|p| p.into()).collect();

    let template = PersonsTemplate { persons, new_person: None, edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

async fn person_cancel(
    Path(id): Path<String>,
    State(state): State<AppState>,
) -> impl IntoResponse {
    info!(id = %id, "Handling person_cancel request");
    println!("person_cancel: id={}", id);

    let persons = state.persons.read().unwrap().clone();
    let persons = persons.into_iter().map(|p| p.into()).collect();
    let template = PersonsTemplate { persons, new_person: None, edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

// -- Add new person flow --

async fn person_add(State(state): State<AppState>) -> impl IntoResponse {
    info!("Handling person_add request");
    // Load current persons or defaults
    let persons = state.persons.read().unwrap().clone();
    let persons = persons.into_iter().map(|p| p.into()).collect();

    // Create a placeholder new person with a fresh UUID and empty names
    let new_person = PersonData { id: Uuid::new_v4().to_string(), firstname: String::new(), lastname: String::new() };

    // Re-render the persons list with a blank edit row at the bottom
    let template = PersonsTemplate { persons, new_person: Some(new_person.into()), edit_person_id: None };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events)
}

// Note: No separate create/cancel_new handlers are needed. The standard
// save/cancel handlers are used for both existing and newly added rows.


