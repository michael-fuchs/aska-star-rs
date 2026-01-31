use tracing::info;
use crate::home::{TAB_SIGNAL, Tab};
use askama::Template;
use axum::response::IntoResponse;
use axum::http::HeaderMap;
use aska_star_rs::sse::{sse_stream_events, SseEvent};
use tower_sessions::Session;


#[derive(Template)]
#[template(path = "hal.html")]
struct HalTemplate {  }

impl aska_star_rs::attributes::DatastarTemplate for HalTemplate {}

pub(crate) async fn hal(headers: HeaderMap, _session: Session) -> impl IntoResponse {
    info!("Handling hal request");

    let template = HalTemplate {  };

    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(Tab::HAL))
    );
    sse_stream_events(events).into_response()
}
