use actix_web::{
    Error, HttpMessage, HttpResponse,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    http::header::AUTHORIZATION,
    middleware::Next,
    post, web,
};
use argon2::{
    Algorithm, Argon2, Params, Version,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};
use jsonwebtoken::{Header, Validation, decode, encode, get_current_timestamp};
use serde::{Deserialize, Serialize};
use sqlx::{query, query_as};

use crate::models::{Login, Register, State};
use crate::{errors::ApiError, models::User};

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
}

#[post("/login")]
async fn login(state: web::Data<State>, body: web::Json<Login>) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let body = body.into_inner();

    let my_user: User = query_as("SELECT id, username, password FROM users WHERE username = $1")
        .bind(&body.username)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::InvalidCredentials)?;

    let parsed_hash = PasswordHash::new(&my_user.password)?;

    let argon2 = Argon2::new_with_secret(
        state.secret.as_bytes(),
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )?;

    argon2
        .verify_password(body.password.as_bytes(), &parsed_hash)
        .map_err(|_| ApiError::InvalidCredentials)?;

    let claims = Claims {
        sub: body.username.clone(),
        exp: get_current_timestamp() + 3600,
    };

    let token =
        encode(&Header::default(), &claims, &state.encoding_key).map_err(|_| ApiError::Internal)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "token": token })))
}

#[post("/register")]
async fn register(
    state: web::Data<State>,
    body: web::Json<Register>,
) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let body = body.into_inner();
    let argon2 = Argon2::new_with_secret(
        state.secret.as_bytes(),
        Algorithm::default(),
        Version::default(),
        Params::default(),
    )?;

    let password_hash = argon2.hash_password(body.password.as_bytes())?.to_string();

    let rows_affected = query("INSERT INTO users (username, password) VALUES ($1, $2)")
        .bind(body.username)
        .bind(password_hash)
        .execute(&state.db)
        .await
        .map_err(ApiError::Database)?
        .rows_affected();

    if rows_affected == 0 {
        return Err(ApiError::Internal);
    }

    Ok(HttpResponse::Ok().json(serde_json::json!({ "message": "User registered successfully" })))
}

pub async fn require_auth(
    state: web::Data<State>,
    req: ServiceRequest,
    next: Next<impl MessageBody>,
) -> Result<ServiceResponse<impl MessageBody>, Error> {
    let token = req
        .headers()
        .get(AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| h.strip_prefix("Bearer "))
        .ok_or(ApiError::Unauthorized)?;

    let data = decode::<Claims>(token, &state.decoding_key, &Validation::default())
        .map_err(|_| ApiError::Unauthorized)?;

    req.extensions_mut().insert(data.claims);
    next.call(req).await
}
