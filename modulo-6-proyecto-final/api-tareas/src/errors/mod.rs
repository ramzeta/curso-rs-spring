use actix_web::{error::ResponseError, HttpResponse};
use std::fmt;

#[derive(Debug)]
pub enum ApiError {
    NoEncontrado(String),
    ErrorBaseDatos(String),
    ErrorValidacion(String),
    ErrorInterno(String),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::NoEncontrado(msg) => write!(f, "No encontrado: {}", msg),
            ApiError::ErrorBaseDatos(msg) => write!(f, "Error de base de datos: {}", msg),
            ApiError::ErrorValidacion(msg) => write!(f, "Error de validación: {}", msg),
            ApiError::ErrorInterno(msg) => write!(f, "Error interno: {}", msg),
        }
    }
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            ApiError::NoEncontrado(msg) => HttpResponse::NotFound().json(serde_json::json!({
                "error": "not_found",
                "message": msg
            })),
            ApiError::ErrorBaseDatos(msg) => {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "database_error",
                    "message": msg
                }))
            }
            ApiError::ErrorValidacion(msg) => HttpResponse::BadRequest().json(serde_json::json!({
                "error": "validation_error",
                "message": msg
            })),
            ApiError::ErrorInterno(msg) => {
                HttpResponse::InternalServerError().json(serde_json::json!({
                    "error": "internal_error",
                    "message": msg
                }))
            }
        }
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        match error {
            sqlx::Error::RowNotFound => {
                ApiError::NoEncontrado("Recurso no encontrado".to_string())
            }
            _ => ApiError::ErrorBaseDatos(error.to_string()),
        }
    }
}
