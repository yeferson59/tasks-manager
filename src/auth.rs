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
use jsonwebtoken::{Validation, decode};
use serde::{Deserialize, Serialize};
use sqlx::{query, query_as};

use crate::models::{Login, Register, State};
use crate::refresh::issue_tokens;
use crate::{errors::ApiError, models::User};

#[derive(Serialize, Deserialize, Clone)]
pub struct UserClaim {
    pub id: i32,
    pub username: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub username: String,
    pub exp: u64,
}

impl Claims {
    pub fn user_id(&self) -> Result<i32, ApiError> {
        self.sub.parse().map_err(|_| ApiError::Unauthorized)
    }
}

#[post("/login")]
async fn login(state: web::Data<State>, body: web::Json<Login>) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let body = body.into_inner();

    let password = body.password;
    let secret = state.secret.clone();

    let user: User = query_as("SELECT id, username, password FROM users WHERE username = $1")
        .bind(&body.username)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::InvalidCredentials)?;

    web::block(move || -> Result<(), ApiError> {
        let parsed_hash = PasswordHash::new(&user.password)?;
        let argon2 = Argon2::new_with_secret(
            secret.as_bytes(),
            Algorithm::default(),
            Version::default(),
            Params::default(),
        )?;
        argon2
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| ApiError::InvalidCredentials)?;
        Ok(())
    })
    .await
    .map_err(|_| ApiError::Internal)??;

    let mut conn = state.db.acquire().await?;

    issue_tokens(&state, &mut conn, user.id).await
}

#[post("/register")]
async fn register(
    state: web::Data<State>,
    body: web::Json<Register>,
) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let body = body.into_inner();

    let password = body.password;
    let secret = state.secret.clone();

    let password_hash = web::block(move || -> Result<String, ApiError> {
        let argon2 = Argon2::new_with_secret(
            secret.as_bytes(),
            Algorithm::default(),
            Version::default(),
            Params::default(),
        )?;
        Ok(argon2.hash_password(password.as_bytes())?.to_string())
    })
    .await
    .map_err(|_| ApiError::Internal)??;

    query("INSERT INTO users (username, password) VALUES ($1, $2)")
        .bind(body.username)
        .bind(password_hash)
        .execute(&state.db)
        .await
        .map_err(|e| match e.as_database_error() {
            Some(db) if db.is_unique_violation() => ApiError::UsernameTaken,
            _ => ApiError::Database(e),
        })?;

    Ok(HttpResponse::Created()
        .json(serde_json::json!({ "message": "User registered successfully" })))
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
