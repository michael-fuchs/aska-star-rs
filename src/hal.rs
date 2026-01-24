use askama::Template;
use axum::response::IntoResponse;
use tower_sessions::Session;
use crate::person::{some_persons, Persons, PersonsTemplate};
use crate::sse_stream_id;


#[derive(Template)]
#[template(path = "hal.html")]
struct HalTemplate {  }

pub(crate) async fn hal(session: Session) -> impl IntoResponse {
    let template = HalTemplate {  };
    sse_stream_id("content".to_string(), template.render().unwrap())
}
