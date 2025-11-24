use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use validator::Validate;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum EstadoTarea {
    Pendiente,
    EnProgreso,
    Completada,
}

impl std::fmt::Display for EstadoTarea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EstadoTarea::Pendiente => write!(f, "pendiente"),
            EstadoTarea::EnProgreso => write!(f, "enprogreso"),
            EstadoTarea::Completada => write!(f, "completada"),
        }
    }
}

impl std::str::FromStr for EstadoTarea {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pendiente" => Ok(EstadoTarea::Pendiente),
            "enprogreso" => Ok(EstadoTarea::EnProgreso),
            "completada" => Ok(EstadoTarea::Completada),
            _ => Err(format!("Estado inválido: {}", s)),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Tarea {
    pub id: i64,
    pub titulo: String,
    pub descripcion: Option<String>,
    pub estado: String,
    pub creada_en: String,
    pub actualizada_en: String,
}

#[derive(Debug, Deserialize, Validate)]
pub struct CrearTarea {
    #[validate(length(min = 1, max = 200, message = "El título debe tener entre 1 y 200 caracteres"))]
    pub titulo: String,
    #[validate(length(max = 1000, message = "La descripción no puede tener más de 1000 caracteres"))]
    pub descripcion: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ActualizarTarea {
    #[validate(length(min = 1, max = 200))]
    pub titulo: Option<String>,
    pub descripcion: Option<String>,
    pub estado: Option<String>,
}
