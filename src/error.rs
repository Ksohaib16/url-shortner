use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use serde_json::json;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("no link found for the given code")]
    NotFound,

    #[error("the provided alias is already taken")]
    AliasTaken,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            AppError::AliasTaken => (StatusCode::CONFLICT, "alias_taken"),
        };

        let body = json!({
            "error": code,
            "message": self.to_string(),
        });

        (status, Json(body)).into_response()
    }
}
