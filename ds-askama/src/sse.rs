use tracing::info;
use std::convert::Infallible;
use std::fmt::Display;
use async_stream::stream;
use axum::response::{IntoResponse, Sse};
use axum::response::sse::Event;
use crate::signals::Signal;
use datastar::prelude::*;

pub enum SseEvent {
    Signal(&'static str, String),
    Element(String, String),
}

impl SseEvent {
    pub fn signal<T: Display>(signal: Signal<T>) -> Self {
        Self::Signal(signal.signal.name, signal.value.value.to_string())
    }

    pub fn element(id: impl Into<String>, response: impl Into<String>) -> Self {
        Self::Element(id.into(), response.into())
    }
}

impl From<SseEvent> for Event {
    fn from(sse_event: SseEvent) -> Self {
        match sse_event {
            SseEvent::Signal(name, value) => PatchSignals::new(format!(r#"{{"{name}": "{value}"}}"#)).write_as_axum_sse_event(),
            SseEvent::Element(id, response) => PatchElements::new(response).id(id).write_as_axum_sse_event(),
        }
    }
}

impl Display for SseEvent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SseEvent::Signal(name, value) => write!(f, "Signal: {}={}", name, value),
            SseEvent::Element(id, response) => write!(f, "Element: {}={}", id, response),
        }
    }
}


pub fn sse_stream_events(events: Vec<SseEvent>) -> impl IntoResponse {
    Sse::new(stream! {
        for event in events {
            info!("Sending SSE event: {}", event);
            yield Ok::<_, Infallible>(event.into());
        }
    })
}

