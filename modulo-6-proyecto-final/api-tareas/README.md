# API de Gestión de Tareas

API REST completa construida con Actix-web y SQLx.

## Características

- CRUD completo de tareas
- Validación de datos
- Manejo de errores robusto
- Base de datos SQLite
- Logging
- Filtrado por estado

## Requisitos

- Rust 1.70+
- SQLite3

## Instalación

```bash
# Clonar el repositorio
cd modulo-6-proyecto-final/api-tareas

# Instalar dependencias
cargo build

# Ejecutar
cargo run
```

El servidor se iniciará en `http://127.0.0.1:8080`

## Endpoints

### Health Check

```bash
GET /api/health
```

### Obtener todas las tareas

```bash
GET /api/tareas
```

### Filtrar tareas por estado

```bash
GET /api/tareas?estado=pendiente
GET /api/tareas?estado=enprogreso
GET /api/tareas?estado=completada
```

### Obtener una tarea

```bash
GET /api/tareas/{id}
```

### Crear una tarea

```bash
POST /api/tareas
Content-Type: application/json

{
  "titulo": "Aprender Rust",
  "descripcion": "Completar el curso de Rust"
}
```

### Actualizar una tarea

```bash
PUT /api/tareas/{id}
Content-Type: application/json

{
  "titulo": "Aprender Rust Avanzado",
  "descripcion": "Completar módulos avanzados",
  "estado": "enprogreso"
}
```

### Eliminar una tarea

```bash
DELETE /api/tareas/{id}
```

## Ejemplos con curl

```bash
# Health check
curl http://localhost:8080/api/health

# Crear tarea
curl -X POST http://localhost:8080/api/tareas \
  -H "Content-Type: application/json" \
  -d '{"titulo":"Mi primera tarea","descripcion":"Descripción de la tarea"}'

# Obtener todas las tareas
curl http://localhost:8080/api/tareas

# Obtener una tarea específica
curl http://localhost:8080/api/tareas/1

# Actualizar tarea
curl -X PUT http://localhost:8080/api/tareas/1 \
  -H "Content-Type: application/json" \
  -d '{"estado":"completada"}'

# Eliminar tarea
curl -X DELETE http://localhost:8080/api/tareas/1

# Filtrar por estado
curl http://localhost:8080/api/tareas?estado=pendiente
```

## Testing

```bash
# Ejecutar tests
cargo test

# Ejecutar tests con output
cargo test -- --nocapture
```

## Estructura del Proyecto

```
api-tareas/
├── src/
│   ├── main.rs           # Punto de entrada
│   ├── models/
│   │   └── tarea.rs      # Modelos de datos
│   ├── handlers/
│   │   └── tareas.rs     # Controladores HTTP
│   ├── db/
│   │   └── mod.rs        # Operaciones de BD
│   └── errors/
│       └── mod.rs        # Manejo de errores
├── Cargo.toml
└── README.md
```

## Estados de Tarea

- `pendiente`: Tarea creada pero no iniciada
- `enprogreso`: Tarea en desarrollo
- `completada`: Tarea finalizada

## Manejo de Errores

La API devuelve respuestas JSON con el siguiente formato para errores:

```json
{
  "error": "validation_error",
  "message": "El título debe tener entre 1 y 200 caracteres"
}
```

Tipos de errores:
- `not_found`: Recurso no encontrado (404)
- `validation_error`: Error de validación (400)
- `database_error`: Error de base de datos (500)
- `internal_error`: Error interno del servidor (500)

## Próximos Pasos

1. Agregar autenticación JWT
2. Implementar paginación
3. Agregar búsqueda de texto completo
4. Implementar WebSockets para actualizaciones en tiempo real
5. Agregar documentación OpenAPI/Swagger
6. Implementar rate limiting
7. Agregar métricas y monitoreo

## Licencia

MIT
