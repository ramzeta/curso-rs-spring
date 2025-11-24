mod db;
mod errors;
mod handlers;
mod models;

use actix_web::{middleware::Logger, web, App, HttpServer};
use env_logger::Env;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Inicializar logger
    env_logger::init_from_env(Env::default().default_filter_or("info"));

    // Inicializar base de datos
    let pool = db::init_db().await.expect("Error inicializando la base de datos");

    log::info!("Iniciando servidor en http://127.0.0.1:8080");

    // Configurar y ejecutar servidor
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .service(
                web::scope("/api")
                    .route("/health", web::get().to(handlers::tareas::health_check))
                    .service(
                        web::scope("/tareas")
                            .route("", web::get().to(handlers::tareas::obtener_tareas))
                            .route("", web::post().to(handlers::tareas::crear_tarea))
                            .route("/{id}", web::get().to(handlers::tareas::obtener_tarea))
                            .route(
                                "/{id}",
                                web::put().to(handlers::tareas::actualizar_tarea),
                            )
                            .route(
                                "/{id}",
                                web::delete().to(handlers::tareas::eliminar_tarea),
                            ),
                    ),
            )
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
