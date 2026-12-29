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
    InvalidCredentials,
    PasswordHashError,
    UsernameTaken,
}

impl From<Error> for ApiError {
    fn from(e: Error) -> Self {
        ApiError::Database(e)
    }
}

impl From<argon2::Error> for ApiError {
    fn from(_: argon2::Error) -> Self {
        ApiError::PasswordHashError
    }
}

impl From<argon2::password_hash::phc::Error> for ApiError {
    fn from(_: argon2::password_hash::phc::Error) -> Self {
        ApiError::PasswordHashError
    }
}

impl From<argon2::password_hash::Error> for ApiError {
    fn from(_: argon2::password_hash::Error) -> Self {
        ApiError::PasswordHashError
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
            ApiError::InvalidCredentials => writeln!(f, "Invalid credentials"),
            ApiError::PasswordHashError => writeln!(f, "Password hashing error"),
            ApiError::UsernameTaken => writeln!(f, "Username is already taken"),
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
            ApiError::InvalidCredentials => StatusCode::UNAUTHORIZED,
            ApiError::PasswordHashError => StatusCode::INTERNAL_SERVER_ERROR,
            ApiError::UsernameTaken => StatusCode::CONFLICT,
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
