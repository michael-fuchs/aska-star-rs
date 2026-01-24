mod images;
mod person;
mod hal;
mod person_details;

use std::convert::Infallible;
use askama::Template;
use async_stream::stream;
use axum::{Router,
           routing::{get, patch, post},
           response::{Html, IntoResponse, Sse, sse::Event},
           http::{header, HeaderMap, HeaderValue, StatusCode},};
use tower_http::services::ServeDir;
use datastar::axum::ReadSignals;
use datastar::prelude::PatchElements;
use serde::{Deserialize, Serialize};
use tower_sessions::{MemoryStore, Session, SessionManagerLayer};
use crate::person::{some_persons, Persons, PersonData};

#[tokio::main]
async fn main() {
    let state = AppState {};

    // Simple in-memory session store for demo purposes.
    // In production, choose a persistent store and a stable signing key.
    let store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(store).with_name("dsf-session");

    let app = Router::new()
        .route("/", get(home))
        .nest("/person", person::person_router())
        .route("/images", post(images::images))
        .route("/image", get(images::image))
        .route("/hal", get(hal::hal))
        .nest_service("/static", ServeDir::new("static"))
        .layer(session_layer)
        .with_state(state.clone());

    let bind_addr = "0.0.0.0:2999".to_string();
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind {}: {}", bind_addr, e));

    println!("Listening on http://{}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}

#[derive(Clone)]
pub struct AppState {}

async fn home(session: Session ) -> impl IntoResponse {
    let persons =  some_persons();
    session.insert("persons", &persons).await.unwrap();
    let homeTemplate = HomeTemplate { persons, new_person: None, edit_person_id: None };
    match homeTemplate.render() {
        Ok(s) => Html(s),
        Err(e) => Html(format!("<h1>Startseite</h1><p>Rendering-Fehler: {e}</p>")),
    }
}

#[derive(Template)]
#[template(path = "home.html")]
struct HomeTemplate {
    persons: Persons,
    new_person: Option<PersonData>,
    edit_person_id: Option<String>,
}



fn sse_stream(response: String) -> impl IntoResponse {
    Sse::new(stream! {
        let response_string = response.as_str();
        let patch = PatchElements::new(response_string);
        let sse_event = patch.write_as_axum_sse_event();
        yield Ok::<_, Infallible>(sse_event);
    })
}

fn sse_stream_id(id: String, response: String) -> impl IntoResponse {
    Sse::new(stream! {
        let response_string = response.as_str();
        let patch = PatchElements::new(response_string)
            .id(id);
        let sse_event = patch.write_as_axum_sse_event();
        yield Ok::<_, Infallible>(sse_event);
    })
}