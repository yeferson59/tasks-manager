use crate::auth::Claims;
use crate::models::State;
use crate::{auth, handlers, refresh};
use actix_web::{
    App,
    http::{Method, StatusCode},
    test, web,
};
use jsonwebtoken::{DecodingKey, EncodingKey};
use jsonwebtoken::{Header, encode, get_current_timestamp};
use serde_json::{Value, json};
use sqlx::PgPool;

fn state(db: PgPool) -> web::Data<State> {
    web::Data::new(State {
        db,
        encoding_key: EncodingKey::from_secret(b"secreto-de-prueba").unwrap(),
        decoding_key: DecodingKey::from_secret(b"secreto-de-prueba").unwrap(),
        secret: "secreto-de-prueba".into(),
    })
}

#[sqlx::test]
async fn crea_y_lista_tareas(db: PgPool) {
    let app = test::init_service(
        App::new()
            .app_data(state(db))
            .service(auth::login)
            .service(auth::register)
            .configure(handlers::config),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/register")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::post()
        .uri("/login")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let body: Value = test::call_and_read_body_json(&app, req).await;
    let bearer = format!("Bearer {}", body["token"].as_str().unwrap());

    let req = test::TestRequest::post()
        .uri("/tasks")
        .insert_header(("Authorization", bearer.clone()))
        .set_json(json!({ "title": "Aprender tests" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::get()
        .uri("/tasks")
        .insert_header(("Authorization", bearer))
        .to_request();
    let tasks: Value = test::call_and_read_body_json(&app, req).await;
    assert_eq!(tasks[0]["title"], "Aprender tests");
}

#[sqlx::test]
async fn sin_token_da_401(db: PgPool) {
    let app = test::init_service(App::new().app_data(state(db)).configure(handlers::config)).await;

    let req = test::TestRequest::get().uri("/tasks").to_request();
    let err = test::try_call_service(&app, req).await.err().unwrap();
    assert_eq!(
        err.as_response_error().status_code(),
        StatusCode::UNAUTHORIZED
    );
}

async fn user_token(db: &PgPool, username: &str) -> String {
    let id: i32 =
        sqlx::query_scalar("INSERT INTO users (username, password) VALUES ($1, 'x') RETURNING id")
            .bind(username)
            .fetch_one(db)
            .await
            .unwrap();

    let claims = Claims {
        sub: id.to_string(),
        username: username.into(),
        exp: get_current_timestamp() + 60,
    };
    let key = EncodingKey::from_secret(b"secreto-de-prueba").unwrap();
    format!(
        "Bearer {}",
        encode(&Header::default(), &claims, &key).unwrap()
    )
}

#[sqlx::test]
async fn valid_other_tasks(db: PgPool) {
    let ana = user_token(&db, "ana").await;
    let leo = user_token(&db, "leo").await;

    let app = test::init_service(App::new().app_data(state(db)).configure(handlers::config)).await;

    let req = test::TestRequest::post()
        .uri("/tasks")
        .insert_header(("Authorization", ana.clone()))
        .set_json(json!({ "title": "Tarea de Ana" }))
        .to_request();
    let task: Value = test::call_and_read_body_json(&app, req).await;
    let uri = format!("/tasks/{}", task["id"]);

    for method in [Method::GET, Method::PUT, Method::DELETE] {
        let req = test::TestRequest::default()
            .method(method.clone())
            .uri(&uri)
            .insert_header(("Authorization", leo.clone()))
            .set_json(json!({ "title": "Hackeada" }))
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "falló {method}");
    }

    let req = test::TestRequest::get()
        .uri(&uri)
        .insert_header(("Authorization", ana))
        .to_request();
    let task: Value = test::call_and_read_body_json(&app, req).await;
    assert_eq!(task["title"], "Tarea de Ana");
}

#[sqlx::test]
async fn list_excludes_other_tasks(db: PgPool) {
    let ana = user_token(&db, "ana").await;
    let leo = user_token(&db, "leo").await;

    let app = test::init_service(App::new().app_data(state(db)).configure(handlers::config)).await;

    let req = test::TestRequest::post()
        .uri("/tasks")
        .insert_header(("Authorization", ana))
        .set_json(json!({ "title": "Tarea de Ana" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::get()
        .uri("/tasks")
        .insert_header(("Authorization", leo))
        .to_request();
    let tasks: Value = test::call_and_read_body_json(&app, req).await;
    assert_eq!(tasks, json!([]));
}

#[sqlx::test]
async fn create_the_same_tasks(db: PgPool) {
    let ana = user_token(&db, "ana").await;
    let leo = user_token(&db, "leo").await;

    let app = test::init_service(App::new().app_data(state(db)).configure(handlers::config)).await;

    let req = test::TestRequest::post()
        .uri("/tasks")
        .insert_header(("Authorization", leo))
        .set_json(json!({ "title": "Comprar" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::post()
        .uri("/tasks")
        .insert_header(("Authorization", ana.clone()))
        .set_json(json!({ "title": "Comprar" }))
        .to_request();
    let ana_task: Value = test::call_and_read_body_json(&app, req).await;

    let req = test::TestRequest::get()
        .uri("/tasks?title=Comprar")
        .insert_header(("Authorization", ana))
        .to_request();
    let tasks: Vec<Value> = test::call_and_read_body_json(&app, req).await;
    assert_eq!(tasks.len(), 1);
    assert_eq!(tasks[0]["title"], "Comprar");
    assert_eq!(tasks[0]["id"], ana_task["id"]);
}

#[sqlx::test]
async fn paginates_with_limit_and_after(db: PgPool) {
    let ana = user_token(&db, "ana").await;

    let app = test::init_service(App::new().app_data(state(db)).configure(handlers::config)).await;

    for title in ["Uno", "Dos", "Tres"] {
        let req = test::TestRequest::post()
            .uri("/tasks")
            .insert_header(("Authorization", ana.clone()))
            .set_json(json!({ "title": title }))
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::CREATED);
    }

    let req = test::TestRequest::get()
        .uri("/tasks?limit=2")
        .insert_header(("Authorization", ana.clone()))
        .to_request();
    let page: Vec<Value> = test::call_and_read_body_json(&app, req).await;
    assert_eq!(page.len(), 2);
    assert_eq!(page[0]["title"], "Uno");
    assert_eq!(page[1]["title"], "Dos");

    let last_id = &page[1]["id"];
    let req = test::TestRequest::get()
        .uri(&format!("/tasks?limit=2&after={last_id}"))
        .insert_header(("Authorization", ana))
        .to_request();
    let page: Vec<Value> = test::call_and_read_body_json(&app, req).await;
    assert_eq!(page.len(), 1);
    assert_eq!(page[0]["title"], "Tres");
}

#[sqlx::test]
async fn refused_jwt_token(db: PgPool) {
    let app = test::init_service(
        App::new()
            .app_data(state(db))
            .service(auth::login)
            .service(auth::register)
            .service(refresh::refresh),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/register")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::post()
        .uri("/login")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let body: Value = test::call_and_read_body_json(&app, req).await;
    let refresh_token = body["refresh_token"].as_str().unwrap().to_string();

    let req = test::TestRequest::post()
        .uri("/refresh")
        .set_json(json!({ "refresh_token": refresh_token }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::OK);
    let body: Value = test::read_body_json(res).await;
    let new_refresh_token = body["refresh_token"].as_str().unwrap().to_string();
    assert_ne!(new_refresh_token, refresh_token);

    for rejected in [refresh_token, new_refresh_token] {
        let req = test::TestRequest::post()
            .uri("/refresh")
            .set_json(json!({ "refresh_token": rejected }))
            .to_request();
        let res = test::call_service(&app, req).await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }
}

#[sqlx::test]
async fn me_returns_username_after_login_and_refresh(db: PgPool) {
    let app = test::init_service(
        App::new()
            .app_data(state(db))
            .service(auth::login)
            .service(auth::register)
            .service(refresh::refresh)
            .configure(handlers::config),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/register")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let res = test::call_service(&app, req).await;
    assert_eq!(res.status(), StatusCode::CREATED);

    let req = test::TestRequest::post()
        .uri("/login")
        .set_json(json!({ "username": "admin", "password": "admin123" }))
        .to_request();
    let login: Value = test::call_and_read_body_json(&app, req).await;

    let req = test::TestRequest::post()
        .uri("/refresh")
        .set_json(json!({ "refresh_token": login["refresh_token"] }))
        .to_request();
    let refreshed: Value = test::call_and_read_body_json(&app, req).await;

    for (origin, body) in [("login", login), ("refresh", refreshed)] {
        let token = body["token"].as_str().unwrap();
        let req = test::TestRequest::get()
            .uri("/tasks/me")
            .insert_header(("Authorization", format!("Bearer {token}")))
            .to_request();
        let me: Value = test::call_and_read_body_json(&app, req).await;
        assert_eq!(me["username"], "admin", "falló tras {origin}");
    }
}
