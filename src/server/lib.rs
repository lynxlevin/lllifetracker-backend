mod request_logger;
use actix_session::{
    config::{PersistentSession, SessionMiddlewareBuilder},
    storage::RedisSessionStore,
};
use actix_web::{cookie, web::scope, Scope};
use common::settings::types::Settings;
use web_adapters::{
    action_routes, action_track_routes, ambition_routes, auth_routes, diary_routes, direction_category_routes,
    direction_routes, journal_routes, reading_note_routes, tag_routes, thinking_note_routes,
};

pub use request_logger::RequestLogger;
pub use web_adapters::auth_middleware;

pub async fn get_preps_for_redis_session_store(
    settings: &Settings,
    redis_url: &str,
) -> (RedisSessionStore, cookie::Key) {
    let secret_key = cookie::Key::from(settings.secret.hmac_secret.as_bytes());
    let redis_store = RedisSessionStore::new(redis_url)
        .await
        .expect("Error on getting RedisSessionStore");
    (redis_store, secret_key)
}

pub fn setup_session_middleware_builder(
    builder: SessionMiddlewareBuilder<RedisSessionStore>,
    settings: &Settings,
) -> SessionMiddlewareBuilder<RedisSessionStore> {
    if settings.debug {
        builder
            .session_lifecycle(
                PersistentSession::default()
                    .session_ttl(cookie::time::Duration::days(settings.application.session_lifetime_days)),
            )
            .cookie_name("sessionId".to_string())
            .cookie_same_site(cookie::SameSite::None)
            .cookie_secure(false)
    } else {
        builder
            .session_lifecycle(
                PersistentSession::default()
                    .session_ttl(cookie::time::Duration::days(settings.application.session_lifetime_days)),
            )
            .cookie_name("sessionId".to_string())
    }
}

pub fn get_routes() -> Scope {
    scope("/api")
        .service(health_check)
        .service(supported_frontend_version)
        .configure(auth_routes)
        .configure(ambition_routes)
        .configure(direction_routes)
        .configure(action_routes)
        .configure(reading_note_routes)
        .configure(tag_routes)
        .configure(action_track_routes)
        .configure(journal_routes)
        .configure(diary_routes)
        .configure(direction_category_routes)
        .configure(thinking_note_routes)
}

#[actix_web::get("/health-check")]
pub async fn health_check() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().json("Application is safe and healthy.")
}

#[actix_web::get("/supported_frontend_version")]
pub async fn supported_frontend_version() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().json("20261229_1155")
}
