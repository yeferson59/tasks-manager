use actix_web::{HttpResponse, get};

use crate::errors::ApiError;

#[get("/health")]
async fn health() -> Result<HttpResponse, ApiError> {
    Ok(HttpResponse::Ok().json(serde_json::json!({"status": "ok"})))
}
