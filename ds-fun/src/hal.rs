use tracing::info;
use crate::{TAB_SIGNAL, HomeTemplate, Tab, is_datastar};
use askama::Template;
use axum::response::IntoResponse;
use axum::http::HeaderMap;
use ds_askama::sse::{sse_stream_events, SseEvent};
use tower_sessions::Session;


#[derive(Template)]
#[template(path = "hal.html")]
struct HalTemplate {  }

impl ds_askama::attributes::DatastarTemplate for HalTemplate {}

pub(crate) async fn hal(headers: HeaderMap, _session: Session) -> impl IntoResponse {
    info!("Handling hal request");
    let template = HalTemplate {  };

    if is_datastar(&headers) {
        let events = vec!(
            SseEvent::element("content".to_string(), template.render().unwrap()),
            SseEvent::signal(TAB_SIGNAL.signal(Tab::HAL))
        );
        sse_stream_events(events).into_response()
    } else {
        HomeTemplate { tab: Tab::HAL, content: template }.into_response()
    }
}
