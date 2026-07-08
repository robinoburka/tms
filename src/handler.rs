use crate::config::{self, Route};
use axum::body::Bytes;
use axum::http;
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::IntoResponse;
use axum::response::Response;
use std::sync::Arc;
use tokio::io::AsyncReadExt;
use tracing::error;

impl Route {
    /// Picks the first body_match rule whose criteria are all satisfied by
    /// `body` (parsed as a JSON object), falling back to the route's own
    /// response if none match, `body_match` is empty, or `body` isn't a JSON object.
    pub fn select_response(&self, body: &[u8]) -> &config::Response {
        if self.body_match.is_empty() {
            return &self.response;
        }

        if let Ok(serde_json::Value::Object(obj)) = serde_json::from_slice(body) {
            for rule in &self.body_match {
                let matched = rule
                    .matcher
                    .iter()
                    .all(|(key, expected)| obj.get(key).is_some_and(|v| expected.matches(v)));
                if matched {
                    return &rule.response;
                }
            }
        }

        &self.response
    }
}

#[derive(thiserror::Error, Debug)]
pub enum HandlerError {
    #[error("Cannot load file: {0}")]
    FileNotLoaded(#[from] std::io::Error),
    #[error("MIME type detection error: {0}")]
    MimeDetection(#[from] header::InvalidHeaderValue),
    #[error("Can't create a response: {0}")]
    Response(#[from] http::Error),
}
impl IntoResponse for HandlerError {
    fn into_response(self) -> Response {
        error!("Handler Error: {}", self);
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Internal Server Error: {}", self),
        )
            .into_response()
    }
}

pub async fn handler(route: Arc<Route>, body: Bytes) -> Result<Response, HandlerError> {
    let response = route.select_response(&body);
    build_response(response).await
}

async fn build_response(response: &config::Response) -> Result<Response, HandlerError> {
    let status = StatusCode::from_u16(response.resolved_status()).unwrap_or(StatusCode::OK);

    let Some(path) = &response.path else {
        return Ok(Response::builder()
            .status(status)
            .body(axum::body::Body::empty())?);
    };

    let mut file = tokio::fs::File::open(path).await?;
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).await?;

    let mime_type = mime_guess::from_path(path).first_or_octet_stream();
    let response: Response = Response::builder()
        .status(status)
        .header(
            header::CONTENT_TYPE,
            HeaderValue::from_str(mime_type.as_ref())?,
        )
        .body(contents.into())?;

    Ok(response)
}
