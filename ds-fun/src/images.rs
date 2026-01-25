use tracing::info;
use askama::Template;
use std::convert::Infallible;

use async_stream::stream;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Sse};
use axum::extract::State;
use datastar::prelude::*;
use datastar::axum::ReadSignals;
use serde::{Deserialize, Serialize};
use ds_askama::sse::{sse_stream_events, SseEvent};
use crate::home::{TAB_SIGNAL, Tab};
use crate::AppState;

#[derive(Template)]
#[template(path = "image/image.html")]
pub struct ImageTabTemplate {
    pub image: ImageTemplate,
}
impl ds_askama::attributes::DatastarTemplate for ImageTabTemplate {}

#[derive(Template)]
#[template(ext = "html", source = r#"
    {% match image %}
    {% when Some with (img) %}
        <img src="/image?t={{ std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() }}" alt="Uploaded image"/>
    {% when None %}
        <p>No image available</p>
    {% endmatch %}
"#)]
pub struct ImageTemplate {
    pub image: Option<StoredImage>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ImageSignal {
    pub contents: String,
    pub name: String,
    pub mime: String,
}

#[derive(Deserialize, Clone, Debug)]
pub struct ImageSignals {
    pub files: Vec<ImageSignal>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct StoredImage {
    pub name: String,
    pub content_type: String,
    pub bytes: Vec<u8>,
}


//
// Handlers
//

/// Handles the switch to the images tab with the default view.
pub async fn image_tab(State(state): State<AppState>) -> impl IntoResponse {
    info!("Handling image_tab request");
    let image_loaded = state.last_image.read().unwrap().is_some();
    let image = ImageTemplate { image: state.last_image.read().unwrap().clone() };
    let template = ImageTabTemplate { image };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(Tab::Image))
    );
    sse_stream_events(events).into_response()
}

/// Store a new image in the app store and update the images container.
pub(crate) async fn images(State(state): State<AppState>, ReadSignals(images): ReadSignals<ImageSignals>) -> impl IntoResponse {
    info!("Handling images upload request");

    // For demo, store only the first valid image into the session
    let new_image: Option<StoredImage> = decode_file(&images).into_iter().next();

    if let Some(img) = new_image {
        // Persist in app state
        let mut last_image = state.last_image.write().unwrap();
        *last_image = Some(img.clone());
        info!("Stored image in state: name={}, type={}, bytes={}", img.name, img.content_type, img.bytes.len());
    } else {
        eprintln!("No valid image found in posted signals");
    }

    let image = ImageTemplate { image: state.last_image.read().unwrap().clone() };
    let image_tab = ImageTabTemplate { image };
    let events = vec!(
        SseEvent::element("iamges".to_string(), image_tab.render().unwrap()),
    );
    sse_stream_events(events).into_response()
}

// GET /image — returns the last stored image from the session
pub(crate) async fn image(State(state): State<AppState>) -> axum::response::Response {
    info!("Handling image retrieval request");
    let last_image = state.last_image.read().unwrap();
    match &*last_image {
        Some(img) => {
            let mut headers = HeaderMap::new();
            if let Ok(hv) = HeaderValue::from_str(&img.content_type) {
                headers.insert(header::CONTENT_TYPE, hv);
            }
            (headers, img.bytes.clone()).into_response()
        }
        None => (StatusCode::NOT_FOUND, "No image stored").into_response(),
    }
}



//
// Functions
//

fn parse_data_url(s: &str) -> Option<(String, Vec<u8>)> {
    // Expected: data:<mime>;base64,<payload>
    if !s.starts_with("data:") {
        return None;
    }
    let rest = &s[5..];
    let mut parts = rest.splitn(2, ",");
    let meta = parts.next()?;
    let b64 = parts.next()?;
    // meta like: "image/png;base64" or "image/png;charset=utf-8;base64"
    let mut mime = "application/octet-stream".to_string();
    for (i, seg) in meta.split(';').enumerate() {
        if i == 0 && !seg.is_empty() {
            mime = seg.to_string();
        }
    }
    let bytes = match base64::decode(b64) {
        Ok(b) => b,
        Err(_) => return None,
    };
    Some((mime, bytes))
}

fn decode_file(sig: &ImageSignals) -> Vec<StoredImage> {
    let mut out = Vec::new();

    for signal in &sig.files {
        let name = signal.name.clone();
        let provided_mime = signal.mime.clone();
        let data = &signal.contents;

        // Try to parse a data URL first; if that fails, try raw base64.
        let (content_type, bytes) = if let Some((mime, bytes)) = parse_data_url(data) {
            (mime, bytes)
        } else if let Ok(bytes) = base64::decode(data) {
            (provided_mime, bytes)
        } else {
            // Skip entries that cannot be decoded.
            continue;
        };

        out.push(StoredImage {
            name,
            content_type,
            bytes,
        });
    }

    out
}
