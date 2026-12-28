use actix_web::{HttpResponse, delete, get, middleware::from_fn, post, put, web};
use sqlx::{query, query_as};

use crate::auth::{Claims, require_auth};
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
async fn me(claim: web::ReqData<Claims>) -> Result<web::Json<String>, ApiError> {
    let name = claim.into_inner().sub;

    Ok(web::Json(name))
}

#[get("")]
async fn list(
    state: web::Data<State>,
    filters: web::Query<TaskFilters>,
) -> Result<web::Json<Vec<Task>>, ApiError> {
    let filters = filters.into_inner();

    let tasks: Vec<Task> = match filters.title {
        Some(title) => {
            query_as("SELECT id, title FROM tasks WHERE title ILIKE '%$1%';")
                .bind(&title)
                .fetch_all(&state.db)
                .await?
        }
        None => {
            query_as("SELECT id, title FROM tasks;")
                .fetch_all(&state.db)
                .await?
        }
    };

    Ok(web::Json(tasks))
}

#[get("/{id}")]
async fn get_task(
    state: web::Data<State>,
    id: web::Path<i32>,
) -> Result<web::Json<Task>, ApiError> {
    let task = query_as("SELECT id, title FROM tasks WHERE id = $1;")
        .bind(id.into_inner())
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;

    Ok(web::Json(task))
}

#[put("/{id}")]
async fn update_task(
    state: web::Data<State>,
    id: web::Path<i32>,
    new_body: web::Json<NewTask>,
) -> Result<web::Json<Task>, ApiError> {
    new_body.validate()?;

    let task: Task = query_as("UPDATE tasks SET title = $1 WHERE id = $2 RETURNING id, title;")
        .bind(&new_body.title)
        .bind(id.into_inner())
        .fetch_optional(&state.db)
        .await?
        .ok_or(ApiError::NotFound)?;

    Ok(web::Json(task))
}

#[post("")]
async fn create(
    state: web::Data<State>,
    body: web::Json<NewTask>,
) -> Result<HttpResponse, ApiError> {
    body.validate()?;

    let task: Task = query_as("INSERT INTO tasks(title) VALUES($1) RETURNING id, title;")
        .bind(&body.title)
        .fetch_one(&state.db)
        .await?;

    Ok(HttpResponse::Created().json(task))
}

#[delete("/{id}")]
async fn remove(state: web::Data<State>, id: web::Path<i32>) -> Result<HttpResponse, ApiError> {
    let affected = query("DELETE FROM tasks WHERE id = $1;")
        .bind(id.into_inner())
        .execute(&state.db)
        .await?
        .rows_affected();

    if affected.gt(&0) {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(ApiError::NotFound)
    }
}
