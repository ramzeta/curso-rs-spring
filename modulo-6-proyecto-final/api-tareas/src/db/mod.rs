use sqlx::{sqlite::SqlitePool, Error};
use crate::models::tarea::{Tarea, CrearTarea, ActualizarTarea};

pub async fn init_db() -> Result<SqlitePool, Error> {
    let pool = SqlitePool::connect("sqlite:tareas.db").await?;

    // Crear tabla si no existe
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tareas (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            titulo TEXT NOT NULL,
            descripcion TEXT,
            estado TEXT NOT NULL DEFAULT 'pendiente',
            creada_en TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
            actualizada_en TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}

pub async fn obtener_todas_tareas(pool: &SqlitePool) -> Result<Vec<Tarea>, Error> {
    sqlx::query_as::<_, Tarea>("SELECT * FROM tareas ORDER BY id DESC")
        .fetch_all(pool)
        .await
}

pub async fn obtener_tareas_por_estado(
    pool: &SqlitePool,
    estado: &str,
) -> Result<Vec<Tarea>, Error> {
    sqlx::query_as::<_, Tarea>("SELECT * FROM tareas WHERE estado = ? ORDER BY id DESC")
        .bind(estado)
        .fetch_all(pool)
        .await
}

pub async fn obtener_tarea_por_id(pool: &SqlitePool, id: i64) -> Result<Option<Tarea>, Error> {
    sqlx::query_as::<_, Tarea>("SELECT * FROM tareas WHERE id = ?")
        .bind(id)
        .fetch_optional(pool)
        .await
}

pub async fn crear_tarea(pool: &SqlitePool, tarea: CrearTarea) -> Result<Tarea, Error> {
    let resultado = sqlx::query(
        "INSERT INTO tareas (titulo, descripcion, estado) VALUES (?, ?, 'pendiente')",
    )
    .bind(&tarea.titulo)
    .bind(&tarea.descripcion)
    .execute(pool)
    .await?;

    let id = resultado.last_insert_rowid();

    obtener_tarea_por_id(pool, id)
        .await?
        .ok_or(Error::RowNotFound)
}

pub async fn actualizar_tarea(
    pool: &SqlitePool,
    id: i64,
    tarea: ActualizarTarea,
) -> Result<Option<Tarea>, Error> {
    // Primero verificar que existe
    let tarea_existente = obtener_tarea_por_id(pool, id).await?;

    if tarea_existente.is_none() {
        return Ok(None);
    }

    // Construir query dinámicamente
    let mut query = String::from("UPDATE tareas SET actualizada_en = CURRENT_TIMESTAMP");
    let mut bindings: Vec<String> = Vec::new();

    if let Some(titulo) = &tarea.titulo {
        query.push_str(", titulo = ?");
        bindings.push(titulo.clone());
    }

    if let Some(descripcion) = &tarea.descripcion {
        query.push_str(", descripcion = ?");
        bindings.push(descripcion.clone());
    }

    if let Some(estado) = &tarea.estado {
        query.push_str(", estado = ?");
        bindings.push(estado.clone());
    }

    query.push_str(" WHERE id = ?");

    let mut q = sqlx::query(&query);
    for binding in bindings {
        q = q.bind(binding);
    }
    q = q.bind(id);

    q.execute(pool).await?;

    obtener_tarea_por_id(pool, id).await
}

pub async fn eliminar_tarea(pool: &SqlitePool, id: i64) -> Result<bool, Error> {
    let resultado = sqlx::query("DELETE FROM tareas WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(resultado.rows_affected() > 0)
}
