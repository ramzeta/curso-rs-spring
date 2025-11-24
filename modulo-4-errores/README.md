# Módulo 4: Manejo de Errores

## Objetivos de Aprendizaje

- Dominar Result<T, E> y Option<T>
- Usar el operador ? para propagación de errores
- Crear errores personalizados
- Implementar manejo de errores robusto

## 1. Result<T, E>

Result es un enum que representa el éxito o el fracaso de una operación.

```rust
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

### Ejemplo básico

```rust
use std::fs::File;
use std::io::Error;

fn abrir_archivo() -> Result<File, Error> {
    File::open("archivo.txt")
}

fn main() {
    match abrir_archivo() {
        Ok(archivo) => println!("Archivo abierto"),
        Err(error) => println!("Error: {:?}", error),
    }
}
```

## 2. Propagación de Errores con ?

El operador ? simplifica la propagación de errores.

```rust
use std::fs::File;
use std::io::{self, Read};

fn leer_archivo() -> Result<String, io::Error> {
    let mut archivo = File::open("archivo.txt")?;
    let mut contenido = String::new();
    archivo.read_to_string(&mut contenido)?;
    Ok(contenido)
}
```

## 3. unwrap y expect

```rust
fn main() {
    // unwrap: panic si es Err
    let archivo = File::open("archivo.txt").unwrap();

    // expect: panic con mensaje personalizado
    let archivo = File::open("archivo.txt")
        .expect("No se pudo abrir el archivo");
}
```

## 4. Errores Personalizados

```rust
use std::fmt;

#[derive(Debug)]
enum MiError {
    ErrorIO(std::io::Error),
    ErrorParseo(String),
    ErrorValidacion(String),
}

impl fmt::Display for MiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MiError::ErrorIO(err) => write!(f, "Error IO: {}", err),
            MiError::ErrorParseo(msg) => write!(f, "Error de parseo: {}", msg),
            MiError::ErrorValidacion(msg) => write!(f, "Error de validación: {}", msg),
        }
    }
}

impl std::error::Error for MiError {}

// Conversión automática de io::Error a MiError
impl From<std::io::Error> for MiError {
    fn from(error: std::io::Error) -> Self {
        MiError::ErrorIO(error)
    }
}
```

## 5. Combinando Result y Option

```rust
fn dividir(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn calcular() -> Result<f64, String> {
    let resultado = dividir(10.0, 2.0)
        .ok_or("División por cero")?;
    Ok(resultado)
}
```

## 6. Métodos útiles de Result y Option

```rust
fn main() {
    let resultado: Result<i32, &str> = Ok(42);

    // map: transforma el valor Ok
    let doble = resultado.map(|x| x * 2);

    // and_then: encadena operaciones
    let triple = resultado.and_then(|x| Ok(x * 3));

    // unwrap_or: valor por defecto
    let valor = resultado.unwrap_or(0);

    // unwrap_or_else: valor por defecto con closure
    let valor = resultado.unwrap_or_else(|_| 0);
}
```

## Ejercicios

Carpeta `ejercicios/`:

1. `01-result.rs` - Trabajar con Result
2. `02-propagacion.rs` - Usar el operador ?
3. `03-errores-personalizados.rs` - Crear errores propios
4. `04-combinadores.rs` - map, and_then, etc.

## Proyecto: Validador de Datos

Implementa un validador que:

- Lee datos de usuario desde archivo
- Valida email, edad, teléfono
- Maneja errores personalizados
- Reporta errores detallados

## Recursos

- [The Rust Book - Chapter 9](https://doc.rust-lang.org/book/ch09-00-error-handling.html)

## Siguiente Módulo

Continúa con [Módulo 5: Colecciones y Genéricos](../modulo-5-colecciones/README.md)
