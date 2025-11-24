use actix_web::{web, HttpResponse, Result};
use sqlx::SqlitePool;
use validator::Validate;

use crate::db;
use crate::errors::ApiError;
use crate::models::tarea::{ActualizarTarea, CrearTarea};

pub async fn obtener_tareas(
    pool: web::Data<SqlitePool>,
    query: web::Query<std::collections::HashMap<String, String>>,
) -> Result<HttpResponse, ApiError> {
    let tareas = if let Some(estado) = query.get("estado") {
        db::obtener_tareas_por_estado(pool.get_ref(), estado).await?
    } else {
        db::obtener_todas_tareas(pool.get_ref()).await?
    };

    Ok(HttpResponse::Ok().json(tareas))
}

pub async fn obtener_tarea(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let tarea = db::obtener_tarea_por_id(pool.get_ref(), *id)
        .await?
        .ok_or_else(|| ApiError::NoEncontrado(format!("Tarea con ID {} no encontrada", id)))?;

    Ok(HttpResponse::Ok().json(tarea))
}

pub async fn crear_tarea(
    pool: web::Data<SqlitePool>,
    tarea: web::Json<CrearTarea>,
) -> Result<HttpResponse, ApiError> {
    // Validar datos de entrada
    tarea
        .validate()
        .map_err(|e| ApiError::ErrorValidacion(e.to_string()))?;

    let nueva_tarea = db::crear_tarea(pool.get_ref(), tarea.into_inner()).await?;

    Ok(HttpResponse::Created().json(nueva_tarea))
}

pub async fn actualizar_tarea(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
    tarea: web::Json<ActualizarTarea>,
) -> Result<HttpResponse, ApiError> {
    // Validar datos de entrada
    tarea
        .validate()
        .map_err(|e| ApiError::ErrorValidacion(e.to_string()))?;

    let tarea_actualizada = db::actualizar_tarea(pool.get_ref(), *id, tarea.into_inner())
        .await?
        .ok_or_else(|| ApiError::NoEncontrado(format!("Tarea con ID {} no encontrada", id)))?;

    Ok(HttpResponse::Ok().json(tarea_actualizada))
}

pub async fn eliminar_tarea(
    pool: web::Data<SqlitePool>,
    id: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let eliminada = db::eliminar_tarea(pool.get_ref(), *id).await?;

    if eliminada {
        Ok(HttpResponse::NoContent().finish())
    } else {
        Err(ApiError::NoEncontrado(format!(
            "Tarea con ID {} no encontrada",
            id
        )))
    }
}

pub async fn health_check() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({
        "status": "ok",
        "version": "1.0.0"
    }))
}
