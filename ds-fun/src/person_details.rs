use crate::{AppState, TAB_SIGNAL};
use askama::Template;
use axum::{extract::Path, response::IntoResponse, routing::{get, patch}, Router};
use datastar::axum::ReadSignals;
use ds_askama::sse::{sse_stream_events, SseEvent};
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use uuid::Uuid;

// Data model: a list of details per person; each detail has its own UUID, property and value
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct PersonDetail {
    pub id: String,
    pub property: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct PersonDetails {
    pub details: Vec<PersonDetail>,
}

impl PersonDetail {
    pub fn new(property: String, value: String) -> Self {
        Self { id: Uuid::new_v4().to_string(), property, value }
    }
}

// Session helpers: store details under a namespaced key per person id
fn session_key(person_id: &str) -> String { format!("person_details:{}", person_id) }

async fn load_details(session: &Session, person_id: &str) -> PersonDetails {
    session
        .get::<PersonDetails>(&session_key(person_id))
        .await
        .unwrap_or(Some(PersonDetails::default()))
        .unwrap_or_default()
}

async fn save_details(session: &Session, person_id: &str, details: &PersonDetails) {
    let _ = session.insert(&session_key(person_id), details).await;
}

// Templates embedded as inline Askama templates
#[derive(Template)]
#[template(source = r#"
<div id="person-details-{{ person_id }}" class="person-details">
    <div style="margin: 6px 0 10px 0;">
        <button class="btn" data-on-click="@get('/person/{{ person_id }}/details/add')">Add detail</button>
    </div>
    <div class="details-grid">
        {% for d in details.details %}
            <div id="{{ d.id }}" class="detail-row">
                <div class="detail-prop">{{ d.property }}</div>
                <div class="detail-val">{{ d.value }}</div>
                <button class="btn" data-on-click="@get('/person/{{ person_id }}/details/{{ d.id }}/edit')">Edit</button>
                <button class="btn" data-on-click="@get('/person/{{ person_id }}/details/{{ d.id }}/delete')">Delete</button>
            </div>
        {% endfor %}
        {% match new_detail %}
        {% when Some with (nd) %}
            <div id="{{ nd.id }}"
                 data-signals-property="'{{ nd.property }}'"
                 data-signals-value="'{{ nd.value }}'">
                <input type="text" name="property" placeholder="Property" data-bind="property"/>
                <input type="text" name="value" placeholder="Value" data-bind="value"/>
                <button class="btn" data-on-click="@patch('/person/{{ person_id }}/details/{{ nd.id }}/save')">Submit</button>
                <button class="btn" data-on-click="@get('/person/{{ person_id }}/details/{{ nd.id }}/cancel')">Cancel</button>
            </div>
        {% when None %}
        {% endmatch %}
    </div>
</div>
"#, ext = "html")]
struct DetailsListTemplate {
    person_id: String,
    details: PersonDetails,
    new_detail: Option<PersonDetail>,
}

// Inline edit row template
#[derive(Template)]
#[template(source = r#"
<div id="{{ detail.id }}"
     data-signals-property="'{{ detail.property }}'"
     data-signals-value="'{{ detail.value }}'">
    <input type="text" name="property" placeholder="Property" data-bind="property"/>
    <input type="text" name="value" placeholder="Value" data-bind="value"/>
    <button class="btn" data-on-click="@patch('/person/{{ person_id }}/details/{{ detail.id }}/save')">Submit</button>
    <button class="btn" data-on-click="@get('/person/{{ person_id }}/details/{{ detail.id }}/cancel')">Cancel</button>
</div>
"#, ext = "html", escape = "none")]
struct DetailEditTemplate {
    person_id: String,
    detail: PersonDetail,
}

#[derive(Deserialize, Clone, Debug)]
pub struct DetailSignals {
    pub property: String,
    pub value: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        // list all details for a person
        .route("/", get(details_list))
        // add a blank detail row at the bottom for inline editing
        .route("/add", get(detail_add))
        // present edit row for existing detail
        .route("/{detail_id}/edit", get(detail_edit))
        // save changes (create or update)
        .route("/{detail_id}/save", patch(detail_save))
        // cancel editing
        .route("/{detail_id}/cancel", get(detail_cancel))
        // delete a detail
        .route("/{detail_id}/delete", get(detail_delete))
}

async fn details_list(Path(person_id): Path<String>, session: Session) -> impl IntoResponse {
    let details = load_details(&session, &person_id).await;
    let template = DetailsListTemplate { person_id, details, new_detail: None };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}

async fn detail_add(Path(person_id): Path<String>, session: Session) -> impl IntoResponse {
    let details = load_details(&session, &person_id).await;
    let new_detail = PersonDetail { id: Uuid::new_v4().to_string(), property: String::new(), value: String::new() };
    let template = DetailsListTemplate { person_id, details, new_detail: Some(new_detail) };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}

async fn detail_edit(Path((person_id, detail_id)): Path<(String, String)>, session: Session) -> impl IntoResponse {
    let mut details = load_details(&session, &person_id).await;
    // find existing or create placeholder with same id
    let detail = if let Some(d) = details.details.iter().find(|d| d.id == detail_id).cloned() {
        d
    } else {
        PersonDetail { id: detail_id, property: String::new(), value: String::new() }
    };
    let template = DetailEditTemplate { person_id: person_id.clone(), detail };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}

async fn detail_save(
    Path((person_id, detail_id)): Path<(String, String)>,
    session: Session,
    ReadSignals(signals): ReadSignals<DetailSignals>,
) -> impl IntoResponse {
    let mut details = load_details(&session, &person_id).await;

    let mut updated = false;
    if let Some(existing) = details.details.iter_mut().find(|d| d.id == detail_id) {
        existing.property = signals.property.clone();
        existing.value = signals.value.clone();
        updated = true;
    }
    if !updated {
        details.details.push(PersonDetail { id: detail_id, property: signals.property, value: signals.value });
    }

    save_details(&session, &person_id, &details).await;

    let template = DetailsListTemplate { person_id: person_id.clone(), details, new_detail: None };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}

async fn detail_cancel(Path((person_id, _detail_id)): Path<(String, String)>, session: Session) -> impl IntoResponse {
    let details = load_details(&session, &person_id).await;
    let template = DetailsListTemplate { person_id: person_id.clone(), details, new_detail: None };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}

async fn detail_delete(Path((person_id, detail_id)): Path<(String, String)>, session: Session) -> impl IntoResponse {
    let mut details = load_details(&session, &person_id).await;
    details.details.retain(|d| d.id != detail_id);
    save_details(&session, &person_id, &details).await;
    let template = DetailsListTemplate { person_id: person_id.clone(), details, new_detail: None };
    let events = vec!(
        SseEvent::element("persons".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(crate::Tab::Persons))
    );
    sse_stream_events(events);
}
