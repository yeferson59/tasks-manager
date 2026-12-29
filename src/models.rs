use jsonwebtoken::{DecodingKey, EncodingKey};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::errors::ApiError;

#[derive(Serialize, FromRow)]
pub struct Task {
    pub id: i32,
    pub title: String,
    pub user_id: i32,
}

#[derive(Serialize, FromRow)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct NewTask {
    pub title: String,
}

impl NewTask {
    pub fn validate(&self) -> Result<(), ApiError> {
        if self.title.trim().is_empty() {
            return Err(ApiError::EmptyTitle);
        }

        Ok(())
    }
}

#[derive(Deserialize)]
pub struct TaskFilters {
    pub title: Option<String>,
    pub after: Option<i32>,
    pub limit: Option<i64>,
}

pub struct State {
    pub db: PgPool,
    pub secret: String,
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
}

#[derive(Deserialize)]
pub struct Login {
    pub username: String,
    pub password: String,
}

impl Login {
    pub fn validate(&self) -> Result<(), ApiError> {
        if self.username.trim().is_empty() || self.password.trim().is_empty() {
            return Err(ApiError::InvalidCredentials);
        }

        Ok(())
    }
}

#[derive(Deserialize)]
pub struct Register {
    pub username: String,
    pub password: String,
}

impl Register {
    pub fn validate(&self) -> Result<(), ApiError> {
        if self.username.trim().is_empty() || self.password.trim().is_empty() {
            return Err(ApiError::InvalidCredentials);
        }

        let password_length = self.password.len();

        if self.username.len() < 2 || (password_length < 8 || password_length > 20) {
            return Err(ApiError::InvalidCredentials);
        }

        if !self.username.chars().all(|c| c.is_alphanumeric()) {
            return Err(ApiError::InvalidCredentials);
        }

        Ok(())
    }
}
