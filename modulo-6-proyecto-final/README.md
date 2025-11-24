# Módulo 6: Proyecto Final - API REST con Actix-web

## Objetivos de Aprendizaje

- Crear una API REST completa con Actix-web
- Integrar base de datos con SQLx
- Implementar CRUD operations
- Manejar autenticación y middleware
- Testing de APIs

## 1. Introducción a Actix-web

Actix-web es un framework web de alto rendimiento para Rust.

```rust
use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};

#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello world!")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .service(hello)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

## 2. Routing y Handlers

```rust
use actix_web::{get, post, web, HttpResponse, Responder};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Usuario {
    nombre: String,
    email: String,
}

#[get("/usuarios")]
async fn obtener_usuarios() -> impl Responder {
    HttpResponse::Ok().json(vec![
        Usuario {
            nombre: "Juan".to_string(),
            email: "juan@example.com".to_string(),
        },
    ])
}

#[post("/usuarios")]
async fn crear_usuario(usuario: web::Json<Usuario>) -> impl Responder {
    HttpResponse::Created().json(usuario.into_inner())
}

#[get("/usuarios/{id}")]
async fn obtener_usuario(id: web::Path<u32>) -> impl Responder {
    HttpResponse::Ok().body(format!("Usuario ID: {}", id))
}
```

## 3. Estado Compartido

```rust
use actix_web::{web, App, HttpServer};
use std::sync::Mutex;

struct AppState {
    contador: Mutex<i32>,
}

async fn incrementar(data: web::Data<AppState>) -> String {
    let mut contador = data.contador.lock().unwrap();
    *contador += 1;
    format!("Contador: {}", contador)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let contador = web::Data::new(AppState {
        contador: Mutex::new(0),
    });

    HttpServer::new(move || {
        App::new()
            .app_data(contador.clone())
            .route("/", web::get().to(incrementar))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

## 4. Integración con SQLx

```rust
use sqlx::postgres::PgPoolOptions;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect("postgres://user:password@localhost/db")
        .await
        .expect("Error conectando a la base de datos");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .service(obtener_usuarios)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

async fn obtener_usuarios(pool: web::Data<PgPool>) -> impl Responder {
    let usuarios = sqlx::query_as::<_, Usuario>("SELECT * FROM usuarios")
        .fetch_all(pool.get_ref())
        .await;

    match usuarios {
        Ok(usuarios) => HttpResponse::Ok().json(usuarios),
        Err(_) => HttpResponse::InternalServerError().finish(),
    }
}
```

## 5. Middleware

```rust
use actix_web::middleware::Logger;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    HttpServer::new(|| {
        App::new()
            .wrap(Logger::default())
            .service(hello)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
```

## 6. Manejo de Errores

```rust
use actix_web::{error, HttpResponse};
use derive_more::{Display, Error};

#[derive(Debug, Display, Error)]
enum MiError {
    #[display(fmt = "Error interno")]
    ErrorInterno,
    #[display(fmt = "Parámetro inválido")]
    ParametroInvalido,
}

impl error::ResponseError for MiError {
    fn error_response(&self) -> HttpResponse {
        match self {
            MiError::ErrorInterno => {
                HttpResponse::InternalServerError().json("Error interno")
            }
            MiError::ParametroInvalido => {
                HttpResponse::BadRequest().json("Parámetro inválido")
            }
        }
    }
}
```

## Proyecto Final: API de Gestión de Tareas

Implementa una API REST completa con:

### Características

1. **CRUD de Tareas**
   - GET /api/tareas - Listar todas
   - GET /api/tareas/{id} - Obtener una tarea
   - POST /api/tareas - Crear tarea
   - PUT /api/tareas/{id} - Actualizar tarea
   - DELETE /api/tareas/{id} - Eliminar tarea

2. **Filtros y Búsqueda**
   - GET /api/tareas?estado=completada
   - GET /api/tareas?search=keyword

3. **Base de Datos**
   - SQLx con PostgreSQL o SQLite
   - Migraciones

4. **Validación**
   - Validar datos de entrada
   - Manejo de errores apropiado

5. **Testing**
   - Tests de integración
   - Tests unitarios

6. **Documentación**
   - OpenAPI/Swagger

### Estructura del Proyecto

```
proyecto-final/
├── src/
│   ├── main.rs
│   ├── models/
│   │   └── tarea.rs
│   ├── handlers/
│   │   └── tareas.rs
│   ├── db/
│   │   └── mod.rs
│   └── errors/
│       └── mod.rs
├── migrations/
│   └── 001_crear_tareas.sql
├── Cargo.toml
└── README.md
```

## Recursos

- [Actix-web Documentation](https://actix.rs/)
- [SQLx Documentation](https://docs.rs/sqlx/)
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)

## Comandos Útiles

```bash
# Crear proyecto
cargo new api-tareas
cd api-tareas

# Agregar dependencias
cargo add actix-web
cargo add tokio --features full
cargo add serde --features derive
cargo add sqlx --features runtime-tokio-native-tls,postgres

# Ejecutar
cargo run

# Tests
cargo test

# Build release
cargo build --release
```

## Siguiente Paso

Despliega tu API en:
- Heroku
- AWS Lambda
- Docker + VPS
- Railway.app
