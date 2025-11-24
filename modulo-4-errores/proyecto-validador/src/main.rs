// Proyecto: Validador de Datos
// Sistema completo de validación con manejo de errores

use std::fmt;

// TODO 1: Define el enum ErrorValidacion
#[derive(Debug)]
enum ErrorValidacion {
    EmailInvalido(String),
    EdadInvalida(String),
    TelefonoInvalido(String),
    CampoVacio(String),
}

impl fmt::Display for ErrorValidacion {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ErrorValidacion::EmailInvalido(email) => {
                write!(f, "Email inválido: {}", email)
            }
            ErrorValidacion::EdadInvalida(msg) => {
                write!(f, "Edad inválida: {}", msg)
            }
            ErrorValidacion::TelefonoInvalido(tel) => {
                write!(f, "Teléfono inválido: {}", tel)
            }
            ErrorValidacion::CampoVacio(campo) => {
                write!(f, "El campo {} no puede estar vacío", campo)
            }
        }
    }
}

impl std::error::Error for ErrorValidacion {}

// TODO 2: Define la struct Usuario
#[derive(Debug)]
struct Usuario {
    nombre: String,
    email: String,
    edad: u32,
    telefono: String,
}

impl Usuario {
    fn nuevo(
        nombre: String,
        email: String,
        edad: u32,
        telefono: String,
    ) -> Result<Usuario, ErrorValidacion> {
        // Validar todos los campos
        validar_nombre(&nombre)?;
        validar_email(&email)?;
        validar_edad(edad)?;
        validar_telefono(&telefono)?;

        Ok(Usuario {
            nombre,
            email,
            edad,
            telefono,
        })
    }
}

// TODO 3: Implementa la validación de nombre
fn validar_nombre(nombre: &str) -> Result<(), ErrorValidacion> {
    if nombre.is_empty() {
        return Err(ErrorValidacion::CampoVacio("nombre".to_string()));
    }
    Ok(())
}

// TODO 4: Implementa la validación de email
fn validar_email(email: &str) -> Result<(), ErrorValidacion> {
    if email.is_empty() {
        return Err(ErrorValidacion::CampoVacio("email".to_string()));
    }
    if !email.contains('@') {
        return Err(ErrorValidacion::EmailInvalido(email.to_string()));
    }
    Ok(())
}

// TODO 5: Implementa la validación de edad
fn validar_edad(edad: u32) -> Result<(), ErrorValidacion> {
    if edad < 18 {
        return Err(ErrorValidacion::EdadInvalida(
            "Debe ser mayor de 18 años".to_string(),
        ));
    }
    if edad > 120 {
        return Err(ErrorValidacion::EdadInvalida(
            "Edad no válida".to_string(),
        ));
    }
    Ok(())
}

// TODO 6: Implementa la validación de teléfono
fn validar_telefono(telefono: &str) -> Result<(), ErrorValidacion> {
    if telefono.is_empty() {
        return Err(ErrorValidacion::CampoVacio("teléfono".to_string()));
    }
    if telefono.len() < 9 {
        return Err(ErrorValidacion::TelefonoInvalido(telefono.to_string()));
    }
    Ok(())
}

fn main() {
    println!("=== Validador de Datos ===\n");

    // Casos de prueba
    let usuarios_prueba = vec![
        ("Juan Pérez", "juan@example.com", 25, "123456789"),
        ("", "maria@example.com", 30, "987654321"),
        ("Carlos", "carlos", 35, "555555555"),
        ("Ana", "ana@example.com", 15, "444444444"),
        ("Luis", "luis@example.com", 40, "123"),
    ];

    for (nombre, email, edad, telefono) in usuarios_prueba {
        match Usuario::nuevo(
            nombre.to_string(),
            email.to_string(),
            edad,
            telefono.to_string(),
        ) {
            Ok(usuario) => {
                println!("✓ Usuario válido: {:?}", usuario.nombre);
            }
            Err(error) => {
                println!("✗ Error: {}", error);
            }
        }
    }
}

/* EJERCICIOS ADICIONALES:
1. Agrega validación de formato de email usando regex
2. Valida que el teléfono solo contenga números
3. Agrega validación de contraseña (mínimo 8 caracteres, etc.)
4. Lee usuarios desde un archivo CSV y valida cada uno
5. Genera un reporte de errores en formato JSON
*/
