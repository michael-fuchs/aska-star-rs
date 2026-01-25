use tracing::info;
use askama::Template;
use std::convert::Infallible;

use async_stream::stream;
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Sse};
use datastar::prelude::*;
use datastar::axum::ReadSignals;
use serde::{Deserialize, Serialize};
use tower_sessions::Session;
use ds_askama::sse::{sse_stream_events, SseEvent};
use crate::{TAB_SIGNAL, HomeTemplate, Tab, is_datastar};

#[derive(Template)]
#[template(path = "image/image.html")]
pub struct ImageTabTemplate {}

impl ds_askama::attributes::DatastarTemplate for ImageTabTemplate {}

pub async fn image_tab(headers: HeaderMap, _session: Session) -> impl IntoResponse {
    info!("Handling image_tab request");
    let template = ImageTabTemplate {};

    if is_datastar(&headers) {
        let events = vec!(
            SseEvent::element("content".to_string(), template.render().unwrap()),
            SseEvent::signal(TAB_SIGNAL.signal(Tab::Image))
        );
        sse_stream_events(events).into_response()
    } else {
        HomeTemplate { tab: Tab::Image, content: template }.into_response()
    }
}

#[derive(Deserialize, Clone, Debug)]
pub struct ImageSignals {
    pub files: Vec<String>,
    pub filesMimes: Vec<String>,
    pub filesNames: Vec<String>,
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
pub(crate) async fn images(session: Session, ReadSignals(images): ReadSignals<ImageSignals>) -> impl IntoResponse {
    info!("Handling images upload request");
    // For demo, store only the first valid image into the session
    let stored: Option<StoredImage> = decode_file(&images).into_iter().next();

    if let Some(img) = stored {
        // Persist in session
        if let Err(e) = session.insert("last_image", &img).await {
            eprintln!("Failed to store image in session: {}", e);
        }
        println!(
            "Stored image in session: name={}, type={}, bytes={}",
            img.name,
            img.content_type,
            img.bytes.len()
        );
    } else {
        eprintln!("No valid image found in posted signals");
    }

    Sse::new(stream! {
        // Update the images container to display the stored image via the new /image route.
        // Add a cache-busting query so the browser doesn't cache previous image contents.
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let elements = format!("<div id='images'><img src='/image?t={}' alt='Uploaded image'/></div>", ts);
        let patch = PatchElements::new(elements);
        let sse_event = patch.write_as_axum_sse_event();
        yield Ok::<_, Infallible>(sse_event);
    })
}

// GET /image — returns the last stored image from the session
pub(crate) async fn image(session: Session) -> axum::response::Response {
    info!("Handling image retrieval request");
    match session.get::<StoredImage>("last_image").await {
        Ok(Some(img)) => {
            let mut headers = HeaderMap::new();
            if let Ok(hv) = HeaderValue::from_str(&img.content_type) {
                headers.insert(header::CONTENT_TYPE, hv);
            }
            (headers, img.bytes).into_response()
        }
        Ok(None) => (StatusCode::NOT_FOUND, "No image stored").into_response(),
        Err(e) => {
            eprintln!("Failed to read image from session: {}", e);
            (StatusCode::INTERNAL_SERVER_ERROR, "Failed to read image").into_response()
        }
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
    // The three vectors are expected to have the same length.
    // We iterate over `files` and pull the corresponding mime and name by index.
    let mut out = Vec::new();

    for i in 0..sig.files.len() {
        let data = &sig.files[i];
        let fallback_name = "upload.bin".to_string();
        let fallback_mime = "application/octet-stream".to_string();

        let name = sig
            .filesNames
            .get(i)
            .cloned()
            .unwrap_or_else(|| fallback_name.clone());
        let provided_mime = sig
            .filesMimes
            .get(i)
            .cloned()
            .unwrap_or_else(|| fallback_mime.clone());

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
