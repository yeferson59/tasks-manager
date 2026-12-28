use std::fmt;

use actix_web::{HttpResponse, ResponseError, http::StatusCode};
use sqlx::Error;

#[derive(Debug)]
pub enum ApiError {
    NotFound,
    EmptyTitle,
    Database(Error),
    Internal,
    Unauthorized,
}

impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        ApiError::Database(e)
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ApiError::NotFound => write!(f, "task Not found"),
            ApiError::EmptyTitle => write!(f, "Title is empty"),
            ApiError::Database(_) => write!(f, "Internal error"),
            ApiError::Internal => write!(f, "Internal error"),
            ApiError::Unauthorized => writeln!(f, "Unauthorized"),
        }
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> StatusCode {
        match self {
            ApiError::EmptyTitle => StatusCode::BAD_REQUEST,
            ApiError::NotFound => StatusCode::NOT_FOUND,
            ApiError::Database(_) => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::Unauthorized => StatusCode::UNAUTHORIZED,
        }
    }

    fn error_response(&self) -> HttpResponse {
        if let ApiError::Database(e) = self {
            eprintln!("Error database: {e}");
        }

        HttpResponse::build(self.status_code())
            .json(serde_json::json!({ "error": self.to_string() }))
    }
}
