use tracing::info;
use askama::Template;

use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse;
use axum::extract::{Multipart, State};
use serde::{Deserialize, Serialize};
use aska_star_rs::sse::{sse_stream_events, SseEvent};
use crate::home::{TAB_SIGNAL, Tab};
use crate::AppState;

#[derive(Template)]
#[template(path = "image/image.html")]
pub struct ImageTabTemplate {
    pub image: ImageTemplate,
}
impl aska_star_rs::attributes::DatastarTemplate for ImageTabTemplate {}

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
    let image = ImageTemplate { image: state.last_image.read().unwrap().clone() };
    let template = ImageTabTemplate { image };
    let events = vec!(
        SseEvent::element("content".to_string(), template.render().unwrap()),
        SseEvent::signal(TAB_SIGNAL.signal(Tab::Image))
    );
    sse_stream_events(events).into_response()
}

/// Store a new image in the app store and update the images container.
pub(crate) async fn images(State(state): State<AppState>, mut multipart: Multipart) -> impl IntoResponse {
    info!("Handling images upload request");

    let mut new_image = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or_default().to_string();
        let file_name = field.file_name().unwrap_or_default().to_string();
        let content_type = field.content_type().unwrap_or_default().to_string();

        if name == "upload" {
            if let Ok(bytes) = field.bytes().await {
                if !bytes.is_empty() {
                    new_image = Some(StoredImage {
                        name: file_name,
                        content_type,
                        bytes: bytes.to_vec(),
                    });
                    break;
                }
            }
        }
    }

    if let Some(img) = new_image {
        // Persist in app state
        let mut last_image = state.last_image.write().unwrap();
        *last_image = Some(img.clone());
        info!("Stored image in state: name={}, type={}, bytes={}", img.name, img.content_type, img.bytes.len());
    } else {
        eprintln!("No valid image found in multipart request");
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



