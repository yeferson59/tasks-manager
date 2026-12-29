use actix_web::{HttpResponse, delete, get, middleware::from_fn, post, put, web};
use sqlx::{query, query_as};

use crate::auth::{Claims, UserClaim, require_auth};
use crate::errors::ApiError;
use crate::models::{NewTask, State, Task, TaskFilters};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/tasks")
            .wrap(from_fn(require_auth))
            .service(list)
            .service(me)
            .service(get_task)
            .service(update_task)
            .service(create)
            .service(remove),
    );
}

#[get("/me")]
async fn me(claim: web::ReqData<Claims>) -> Result<web::Json<UserClaim>, ApiError> {
    let user = claim.into_inner();

    Ok(web::Json(UserClaim {
        id: user.user_id()?,
        username: user.username,
    }))
}

#[get("")]
async fn list(
    claim: web::ReqData<Claims>,
    state: web::Data<State>,
    filters: web::Query<TaskFilters>,
) -> Result<web::Json<Vec<Task>>, ApiError> {
    let filters = filters.into_inner();

    let tasks: Vec<Task> = match filters.title {
        Some(title) => {
            query_as(
                "SELECT id, title, user_id FROM tasks WHERE title ILIKE '%' || $1 || '%' AND user_id = $2;",
            )
            .bind(&title)
            .bind(claim.user_id()?)
            .fetch_all(&state.db)
            .await?
        }
        None => {
            query_as("SELECT id, title, user_id FROM tasks WHERE user_id = $1;")
                .bind(claim.user_id()?)
                .fetch_all(&state.db)
                .await?
        }
    };

    Ok(web::Json(tasks))
}

#[get("/{id}")]
async fn get_task(
    claim: web::ReqData<Claims>,
    state: web::Data<State>,
    id: web::Path<i32>,
) -> Result<web::Json<Task>, ApiError> {
    let task = query_as("SELECT id, title, user_id FROM tasks WHERE id = $1 AND user_id = $2;")
        .bind(id.into_inner())
        .bind(claim.user_id()?)
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;

    Ok(web::Json(task))
}

#[put("/{id}")]
async fn update_task(
    claim: web::ReqData<Claims>,
    state: web::Data<State>,
    id: web::Path<i32>,
    new_body: web::Json<NewTask>,
) -> Result<web::Json<Task>, ApiError> {
    new_body.validate()?;

    let task: Task = query_as(
        "UPDATE tasks SET title = $1 WHERE id = $2 AND user_id = $3 RETURNING id, title, user_id;",
    )
    .bind(&new_body.title)
    .bind(id.into_inner())
    .bind(claim.user_id()?)
    .fetch_optional(&state.db)
    .await?
    .ok_or(ApiError::NotFound)?;

    Ok(web::Json(task))
}

#[post("")]
async fn create(
    claim: web::ReqData<Claims>,
    state: web::Data<State>,
    body: web::Json<NewTask>,
) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let task: Task =
        query_as("INSERT INTO tasks(title, user_id) VALUES($1, $2) RETURNING id, title, user_id;")
            .bind(&body.title)
            .bind(claim.user_id()?)
            .fetch_one(&state.db)
            .await?;

    Ok(HttpResponse::Created().json(task))
}

#[delete("/{id}")]
async fn remove(
    claim: web::ReqData<Claims>,
    state: web::Data<State>,
    id: web::Path<i32>,
) -> Result<HttpResponse, ApiError> {
    let affected = query("DELETE FROM tasks WHERE id = $1 AND user_id = $2;")
        .bind(id.into_inner())
        .bind(claim.user_id()?)
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected.gt(&0) {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(ApiError::NotFound)
    }
}
