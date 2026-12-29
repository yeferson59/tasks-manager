use actix_web::{HttpResponse, post, web};
use actix_web::{middleware::from_fn, web::ReqData};
use jsonwebtoken::{Header, encode, get_current_timestamp};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use sqlx::{PgConnection, query, query_scalar};

use crate::auth::{Claims, require_auth};
use crate::errors::ApiError;
use crate::models::State;

#[derive(Deserialize)]
struct RefreshBody {
    refresh_token: String,
}

fn hash(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

pub async fn issue_tokens(
    state: &State,
    conn: &mut PgConnection,
    user_id: i32,
) -> Result<HttpResponse, ApiError> {
    let username: String = query_scalar("SELECT username FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(&mut *conn)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    let claims = Claims {
        sub: user_id.to_string(),
        username,
        exp: get_current_timestamp() + 15 * 60,
    };
    let access =
        encode(&Header::default(), &claims, &state.encoding_key).map_err(|_| ApiError::Internal)?;

    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| ApiError::Internal)?;
    let refresh_token = hex::encode(bytes);

    query(
        "INSERT INTO refresh_tokens (token_hash, user_id, expires_at)
         VALUES ($1, $2, now() + interval '30 days')",
    )
    .bind(hash(&refresh_token))
    .bind(user_id)
    .execute(conn)
    .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "token": access,
        "refresh_token": refresh_token,
    })))
}

#[post("/refresh")]
async fn refresh(
    state: web::Data<State>,
    body: web::Json<RefreshBody>,
) -> Result<HttpResponse, ApiError> {
    let token_hash = hash(&body.refresh_token);
    let mut tx = state.db.begin().await?;

    let user_id: Option<i32> = query_scalar(
        "UPDATE refresh_tokens SET used_at = now()
         WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now()
         RETURNING user_id",
    )
    .bind(&token_hash)
    .fetch_optional(&mut *tx)
    .await?;

    let Some(user_id) = user_id else {
        query(
            "DELETE FROM refresh_tokens WHERE user_id =
             (SELECT user_id FROM refresh_tokens
              WHERE token_hash = $1 AND used_at IS NOT NULL)",
        )
        .bind(&token_hash)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        return Err(ApiError::Unauthorized);
    };

    let res = issue_tokens(&state, &mut tx, user_id).await?;
    tx.commit().await?;
    Ok(res)
}

#[post("/logout")]
async fn logout(
    state: web::Data<State>,
    body: web::Json<RefreshBody>,
) -> Result<HttpResponse, ApiError> {
    query("DELETE FROM refresh_tokens WHERE token_hash = $1")
        .bind(hash(&body.refresh_token))
        .execute(&state.db)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}

#[post("/logout-all", wrap = "from_fn(require_auth)")]
async fn logout_all(
    state: web::Data<State>,
    claim: ReqData<Claims>,
) -> Result<HttpResponse, ApiError> {
    let claim = claim.into_inner();

    query("DELETE FROM refresh_tokens WHERE user_id = $1")
        .bind(claim.user_id()?)
        .execute(&state.db)
        .await?;

    Ok(HttpResponse::NoContent().finish())
}
