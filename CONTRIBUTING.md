# Contribuyendo al Curso de Rust

Gracias por tu interés en contribuir al curso de Rust. Aquí están las guías para contribuir.

## Cómo Contribuir

### Reportar Errores

- Usa el issue tracker de GitHub
- Describe el error claramente
- Incluye pasos para reproducir
- Menciona el módulo afectado

### Sugerir Mejoras

- Abre un issue con la etiqueta "enhancement"
- Describe la mejora propuesta
- Explica por qué sería útil

### Pull Requests

1. Fork el repositorio
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request

## Guías de Estilo

### Código Rust

- Sigue las convenciones de Rust (usa `cargo fmt`)
- Usa `cargo clippy` para verificar el código
- Escribe comentarios claros en español
- Incluye ejemplos prácticos

### Documentación

- Escribe en español claro y conciso
- Incluye ejemplos de código
- Usa markdown para formatear
- Verifica la ortografía

### Ejercicios

- Proporciona TODOs claros
- Incluye soluciones comentadas
- Varía la dificultad
- Asegúrate de que compilen

### Proyectos

- Deben ser prácticos y relevantes
- Incluye README con instrucciones
- Proporciona ejemplos de uso
- Documenta el código

## Estructura de Módulos

Cada módulo debe tener:

```
modulo-X-nombre/
├── README.md          # Teoría y conceptos
├── ejercicios/        # Ejercicios prácticos
│   ├── 01-tema.rs
│   ├── 02-tema.rs
│   └── ...
└── proyecto-nombre/   # Proyecto práctico
    ├── Cargo.toml
    ├── src/
    └── README.md
```

## Revisión de Código

Todos los PRs serán revisados por:

- Corrección técnica
- Claridad de explicación
- Utilidad pedagógica
- Consistencia con el resto del curso

## Preguntas

Si tienes preguntas, abre un issue con la etiqueta "question".

## Código de Conducta

- Sé respetuoso con todos los contribuyentes
- Acepta críticas constructivas
- Enfócate en lo mejor para el curso
- Mantén un ambiente de aprendizaje positivo

Gracias por contribuir!
