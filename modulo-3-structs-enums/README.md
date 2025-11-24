# Módulo 3: Structs y Enums

## Objetivos de Aprendizaje

- Definir y usar estructuras (structs)
- Implementar métodos y funciones asociadas
- Trabajar con enums y pattern matching
- Entender Option y Result

## 1. Structs

Las structs permiten agrupar datos relacionados.

### Definir y Usar Structs

```rust
struct Usuario {
    nombre: String,
    email: String,
    edad: u32,
    activo: bool,
}

fn main() {
    let usuario1 = Usuario {
        nombre: String::from("Juan"),
        email: String::from("juan@example.com"),
        edad: 30,
        activo: true,
    };

    println!("Usuario: {}", usuario1.nombre);
}
```

### Structs Mutables

```rust
fn main() {
    let mut usuario1 = Usuario {
        nombre: String::from("Juan"),
        email: String::from("juan@example.com"),
        edad: 30,
        activo: true,
    };

    usuario1.email = String::from("nuevo@example.com");
}
```

### Field Init Shorthand

```rust
fn crear_usuario(nombre: String, email: String) -> Usuario {
    Usuario {
        nombre,  // Equivalente a nombre: nombre
        email,   // Equivalente a email: email
        edad: 0,
        activo: true,
    }
}
```

### Struct Update Syntax

```rust
fn main() {
    let usuario1 = Usuario {
        nombre: String::from("Juan"),
        email: String::from("juan@example.com"),
        edad: 30,
        activo: true,
    };

    let usuario2 = Usuario {
        email: String::from("otro@example.com"),
        ..usuario1  // Copia el resto de los campos
    };
}
```

### Tuple Structs

```rust
struct Color(i32, i32, i32);
struct Punto(i32, i32, i32);

fn main() {
    let negro = Color(0, 0, 0);
    let origen = Punto(0, 0, 0);

    println!("R: {}, G: {}, B: {}", negro.0, negro.1, negro.2);
}
```

### Unit-Like Structs

```rust
struct Marcador;

fn main() {
    let m = Marcador;
}
```

## 2. Métodos

Los métodos son funciones definidas en el contexto de una struct.

### Definir Métodos

```rust
struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    // Método que toma &self (referencia inmutable)
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }

    // Método que toma &mut self (referencia mutable)
    fn redimensionar(&mut self, nuevo_ancho: u32, nuevo_alto: u32) {
        self.ancho = nuevo_ancho;
        self.alto = nuevo_alto;
    }

    // Método que toma ownership de self
    fn destruir(self) {
        println!("Destruyendo rectángulo de {}x{}", self.ancho, self.alto);
    }
}

fn main() {
    let mut rect = Rectangulo { ancho: 30, alto: 50 };

    println!("Área: {}", rect.area());

    rect.redimensionar(40, 60);
    println!("Nueva área: {}", rect.area());
}
```

### Funciones Asociadas

```rust
impl Rectangulo {
    // Función asociada (no toma self)
    // Se llama con Rectangulo::cuadrado()
    fn cuadrado(tamano: u32) -> Rectangulo {
        Rectangulo {
            ancho: tamano,
            alto: tamano,
        }
    }
}

fn main() {
    let cuadrado = Rectangulo::cuadrado(20);
}
```

### Múltiples Bloques impl

```rust
impl Rectangulo {
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }
}

impl Rectangulo {
    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }
}
```

## 3. Enums

Los enums permiten definir un tipo que puede ser uno de varios valores posibles.

### Definir Enums

```rust
enum Direccion {
    Norte,
    Sur,
    Este,
    Oeste,
}

fn mover(direccion: Direccion) {
    match direccion {
        Direccion::Norte => println!("Moviendo al norte"),
        Direccion::Sur => println!("Moviendo al sur"),
        Direccion::Este => println!("Moviendo al este"),
        Direccion::Oeste => println!("Moviendo al oeste"),
    }
}
```

### Enums con Datos

```rust
enum Mensaje {
    Salir,
    Mover { x: i32, y: i32 },
    Escribir(String),
    CambiarColor(i32, i32, i32),
}

impl Mensaje {
    fn procesar(&self) {
        match self {
            Mensaje::Salir => println!("Saliendo..."),
            Mensaje::Mover { x, y } => println!("Moviendo a ({}, {})", x, y),
            Mensaje::Escribir(texto) => println!("Texto: {}", texto),
            Mensaje::CambiarColor(r, g, b) => println!("Color: ({}, {}, {})", r, g, b),
        }
    }
}
```

## 4. Pattern Matching

### match

```rust
enum Moneda {
    Centavo,
    Nickel,
    Dime,
    Quarter,
}

fn valor_en_centavos(moneda: Moneda) -> u8 {
    match moneda {
        Moneda::Centavo => 1,
        Moneda::Nickel => 5,
        Moneda::Dime => 10,
        Moneda::Quarter => 25,
    }
}
```

### if let

```rust
fn main() {
    let numero = Some(7);

    // Con match
    match numero {
        Some(7) => println!("Siete!"),
        _ => (),
    }

    // Con if let (más conciso)
    if let Some(7) = numero {
        println!("Siete!");
    }
}
```

## 5. Option<T>

Option representa un valor que puede estar presente o ausente.

```rust
fn dividir(numerador: f64, denominador: f64) -> Option<f64> {
    if denominador == 0.0 {
        None
    } else {
        Some(numerador / denominador)
    }
}

fn main() {
    let resultado = dividir(10.0, 2.0);

    match resultado {
        Some(valor) => println!("Resultado: {}", valor),
        None => println!("No se puede dividir por cero"),
    }

    // O usando if let
    if let Some(valor) = resultado {
        println!("Resultado: {}", valor);
    }

    // O usando unwrap_or
    let valor = resultado.unwrap_or(0.0);
    println!("Resultado: {}", valor);
}
```

## 6. Result<T, E>

Result se usa para operaciones que pueden fallar.

```rust
use std::fs::File;
use std::io::ErrorKind;

fn main() {
    let archivo = File::open("hola.txt");

    let archivo = match archivo {
        Ok(archivo) => archivo,
        Err(error) => match error.kind() {
            ErrorKind::NotFound => {
                println!("Archivo no encontrado");
                return;
            }
            otro_error => {
                panic!("Error al abrir el archivo: {:?}", otro_error);
            }
        },
    };
}
```

## Ejercicios

Completa los ejercicios en la carpeta `ejercicios/`:

1. `01-structs.rs` - Definir y usar structs
2. `02-metodos.rs` - Implementar métodos
3. `03-enums.rs` - Trabajar con enums
4. `04-pattern-matching.rs` - Pattern matching

## Proyecto: Sistema de Gestión de Tareas

Implementa un sistema de gestión de tareas con:

- Struct `Tarea` con título, descripción, estado
- Enum `Estado` (Pendiente, EnProgreso, Completada)
- Métodos para crear, actualizar y listar tareas
- Pattern matching para manejar diferentes estados

## Recursos

- [The Rust Book - Chapter 5](https://doc.rust-lang.org/book/ch05-00-structs.html)
- [The Rust Book - Chapter 6](https://doc.rust-lang.org/book/ch06-00-enums.html)

## Siguiente Módulo

Continúa con [Módulo 4: Manejo de Errores](../modulo-4-errores/README.md)
