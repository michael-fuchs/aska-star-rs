use tracing::info;
mod images;
mod person;
mod hal;
mod repo;
mod home;

use axum::{
    http::HeaderMap,
    response::IntoResponse,
    routing::{get, post},
    Router,
};
use aska_star_rs::signals::SignalDef;
use serde::{Deserialize, Serialize};
use std::fmt::Display;
use tower_http::services::ServeDir;
use tower_sessions::{MemoryStore, SessionManagerLayer};
use askama::Template;
use aska_star_rs::attributes::DatastarTemplate;

use crate::images::image_tab;

use std::sync::{Arc, RwLock};
use crate::repo::PersonData;
use crate::images::StoredImage;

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
        last_image: Arc::new(RwLock::new(None)),
    };

    // Simple in-memory session store for demo purposes.
    // In production, choose a persistent store and a stable signing key.
    let store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(store).with_name("dsf-session");

    let app = Router::new()
        .route("/", get(home::home))
        .nest("/person", person::person_router())
        .route("/images", get(image_tab))
        .route("/images", post(images::images))
        .route("/image", get(images::image))
        .route("/hal", get(hal::hal))
        .nest_service("/static", ServeDir::new("examples/ds-fun/static"))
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
    pub last_image: Arc<RwLock<Option<StoredImage>>>,
}


