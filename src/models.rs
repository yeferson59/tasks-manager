use jsonwebtoken::{DecodingKey, EncodingKey};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};

use crate::errors::ApiError;

#[derive(Serialize, FromRow)]
pub struct Task {
    pub id: i32,
    pub title: String,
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
}

pub struct State {
    pub db: PgPool,
    pub encoding_key: EncodingKey,
    pub decoding_key: DecodingKey,
    pub admin_password: String,
}
