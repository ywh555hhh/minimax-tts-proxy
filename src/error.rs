use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProxyError {
    #[error("Configuration error: {0}")]
    Config(#[from] anyhow::Error),

    #[error("HTTP request failed: {0}")]
    HttpRequest(#[from] reqwest::Error),

    #[error("Invalid voice: {0}")]
    InvalidVoice(String),

    #[error("Upstream API error: {0}")]
    UpstreamError(String),

    #[error("Internal server error")]
    Internal,
}

impl IntoResponse for ProxyError {
    fn into_response(self) -> Response {
        let (status, error_type) = match &self {
            ProxyError::InvalidVoice(_) => (StatusCode::BAD_REQUEST, "invalid_voice"),
            ProxyError::Config(_) => (StatusCode::INTERNAL_SERVER_ERROR, "config_error"),
            ProxyError::UpstreamError(_) => (StatusCode::BAD_GATEWAY, "upstream_error"),
            ProxyError::HttpRequest(_) => (StatusCode::BAD_GATEWAY, "http_error"),
            ProxyError::Internal => (StatusCode::INTERNAL_SERVER_ERROR, "internal_error"),
        };

        let body = json!({
            "error": {
                "message": self.to_string(),
                "type": error_type,
                "code": status.as_u16()
            }
        });

        (status, Json(body)).into_response()
    }
}

pub type Result<T> = std::result::Result<T, ProxyError>;
