mod auth;
mod errors;
mod handlers;
mod health;
mod middleware;
mod models;
mod refresh;
#[cfg(test)]
mod tests;

use actix_cors::Cors;
use actix_files::Files;
use actix_web::{
    App, HttpServer,
    dev::{ServiceRequest, ServiceResponse, fn_service},
    middleware::{Logger, from_fn},
    web,
};
use dotenvy::dotenv;
use jsonwebtoken::{DecodingKey, EncodingKey};
use models::State;
use sqlx::postgres::PgPoolOptions;
use std::env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();

    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    let host = env::var("HOST").unwrap_or("127.0.0.1".into());
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);
    let url = env::var("DATABASE_URL").expect("Doesn`t DATABASE_URL");
    let jwt_secret = env::var("JWT_SECRET").expect("Doesn`t JWT_SECRET");
    let secret = env::var("SECRET").expect("Doesn`t SECRET");

    let db = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(std::time::Duration::from_secs(5))
        .connect(&url)
        .await
        .expect("Can't connect to PostgreSQL");

    sqlx::migrate!().run(&db).await.expect("fails migrations");

    let state = web::Data::new(State {
        db,
        encoding_key: EncodingKey::from_secret(jwt_secret.as_bytes())
            .expect("JWT_SECRET is invalid"),
        decoding_key: DecodingKey::from_secret(jwt_secret.as_bytes())
            .expect("JWT_SECRET is invalid"),
        secret,
    });

    HttpServer::new(move || {
        App::new()
            .wrap(from_fn(middleware::timing))
            .wrap(Cors::permissive())
            .wrap(Logger::default())
            .app_data(state.clone())
            .service(health::health)
            .service(
                web::scope("/api/v1")
                    .service(refresh::refresh)
                    .service(refresh::logout)
                    .service(refresh::logout_all)
                    .service(auth::login)
                    .service(auth::register)
                    .configure(handlers::config),
            )
            .service(
                Files::new("/", "./frontend/dist")
                    .index_file("index.html")
                    .prefer_utf8(true),
            )
            .default_service(fn_service(|req: ServiceRequest| async {
                let (req, _) = req.into_parts();
                let res =
                    actix_files::NamedFile::open("./frontend/dist/index.html")?.into_response(&req);
                Ok(ServiceResponse::new(req, res))
            }))
    })
    .bind((host, port))?
    .run()
    .await
}
