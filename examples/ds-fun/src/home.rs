use std::fmt::Display;
use askama::Template;
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use serde::{Deserialize, Serialize};
use tracing::info;
use aska_star_rs::attributes::DatastarTemplate;
use aska_star_rs::signals::SignalDef;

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
    pub tab: String,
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

#[derive(Template)]
#[template(source = "", ext = "html")]
pub struct EmptyTemplate;

pub fn is_datastar(headers: &HeaderMap) -> bool {
    headers.contains_key("datastar-request")
}

//
// Handlers
//
pub(crate) async fn home() -> impl IntoResponse {
    info!("Handling home request");
    HomeTemplate {
        tab: String::new(),
        content: EmptyTemplate,
    }
}
