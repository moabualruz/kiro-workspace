mod application;
mod domain;
mod infrastructure;
mod interfaces;

use actix_web::{middleware, web, App, HttpResponse, HttpServer};
use diesel::r2d2::{self, ConnectionManager};
use diesel::PgConnection;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    // Load environment variables
    dotenvy::dotenv().ok();

    // Database connection pool
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("Failed to create pool");

    // Run migrations
    {
        let mut conn = pool.get().expect("Failed to get connection");
        conn.run_pending_migrations(MIGRATIONS)
            .expect("Failed to run migrations");
    }

    // Build application state
    let app_state = infrastructure::AppState::new(pool);

    log::info!("Starting server at http://0.0.0.0:8080");

    // Start HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .route("/", web::get().to(|| async { HttpResponse::Ok().body("Rust Actix Hexagonal Architecture API") }))
            .route("/health", web::get().to(|| async { HttpResponse::Ok().body("OK") }))
            .service(web::scope("/api").configure(interfaces::http::configure))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
