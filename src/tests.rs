use actix_web::{App, http::StatusCode, test, web};
use jsonwebtoken::{DecodingKey, EncodingKey};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::models::State;
use crate::{auth, handlers};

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
