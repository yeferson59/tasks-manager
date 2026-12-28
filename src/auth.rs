use actix_web::{
    Error, HttpMessage, HttpResponse,
    body::MessageBody,
    dev::{ServiceRequest, ServiceResponse},
    http::header::AUTHORIZATION,
    middleware::Next,
    post, web,
};
use jsonwebtoken::{Header, Validation, decode, encode, get_current_timestamp};
use serde::{Deserialize, Serialize};

use crate::errors::ApiError;
use crate::models::State;

#[derive(Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,
    pub exp: u64,
}

#[derive(Deserialize)]
struct Login {
    username: String,
    password: String,
}

#[post("/login")]
async fn login(state: web::Data<State>, body: web::Json<Login>) -> Result<HttpResponse, ApiError> {
    if body.username != "admin" || body.password != state.admin_password {
        return Err(ApiError::Unauthorized);
    }

    let claims = Claims {
        sub: body.username.clone(),
        exp: get_current_timestamp() + 3600,
    };
    let token =
        encode(&Header::default(), &claims, &state.encoding_key).map_err(|_| ApiError::Internal)?;

    Ok(HttpResponse::Ok().json(serde_json::json!({ "token": token })))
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
