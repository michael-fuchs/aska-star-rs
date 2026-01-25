use tracing::info;
mod images;
mod person;
mod hal;
mod person_details;
mod repo;

use axum::{
    http::HeaderMap,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use ds_askama::signals::SignalDef;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use tower_http::services::ServeDir;
use tower_sessions::{MemoryStore, SessionManagerLayer};
use askama::Template;
use ds_askama::attributes::DatastarTemplate;

use crate::images::image_tab;

use std::sync::{Arc, RwLock};
use crate::repo::PersonData;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ds_fun=debug,ds_askama=debug".into()),
        )
        .init();

    let state = AppState {
        persons: Arc::new(RwLock::new(repo::some_persons())),
    };

    // Simple in-memory session store for demo purposes.
    // In production, choose a persistent store and a stable signing key.
    let store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(store).with_name("dsf-session");

    let app = Router::new()
        .route("/", get(home))
        .nest("/person", person::person_router())
        .route("/images", post(images::images))
        .route("/images", get(image_tab))
        .route("/image", get(images::image))
        .route("/hal", get(hal::hal))
        .nest_service("/static", ServeDir::new("static"))
        .layer(session_layer)
        .with_state(state.clone());

    let bind_addr = "0.0.0.0:2999".to_string();
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .unwrap_or_else(|e| panic!("failed to bind {}: {}", bind_addr, e));

    info!("Listening on http://{}", listener.local_addr().unwrap());

    axum::serve(listener, app).await.unwrap();
}

#[derive(Clone)]
pub struct AppState {
    pub persons: Arc<RwLock<Vec<PersonData>>>,
}

#[derive(Debug, Deserialize, Serialize, Clone, Copy, PartialEq)]
pub enum Tab {
    Persons,
    Image,
    HAL,
}
impl Display for Tab {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

pub const TAB_SIGNAL: SignalDef = SignalDef::new("tab");
pub const ERROR_SIGNAL: SignalDef = SignalDef::new("error");

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomeTemplate<T: Template> {
    pub tab: Tab,
    pub content: T,
}

impl<T: Template> DatastarTemplate for HomeTemplate<T> {}

impl<T: Template> IntoResponse for HomeTemplate<T> {
    fn into_response(self) -> axum::response::Response {
        match self.render() {
            Ok(html) => axum::response::Html(html).into_response(),
            Err(err) => (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                format!("Failed to render template: {err}"),
            )
                .into_response(),
        }
    }
}

pub fn is_datastar(headers: &HeaderMap) -> bool {
    headers.contains_key("datastar-request")
}

async fn home(headers: HeaderMap, state: axum::extract::State<AppState>) -> impl IntoResponse {
    info!("Handling home request");
    crate::person::persons(headers, state).await
}

