# Módulo 1: Fundamentos de Rust

## Objetivos de Aprendizaje

- Entender la sintaxis básica de Rust
- Trabajar con variables y mutabilidad
- Conocer los tipos de datos fundamentales
- Crear y usar funciones
- Dominar estructuras de control de flujo

## 1. Variables y Mutabilidad

En Rust, las variables son inmutables por defecto. Esto es una decisión de diseño para promover código seguro.

```rust
fn main() {
    // Variable inmutable
    let x = 5;
    println!("El valor de x es: {}", x);

    // x = 6; // Esto daría error

    // Variable mutable
    let mut y = 5;
    println!("El valor de y es: {}", y);
    y = 6;
    println!("Ahora y es: {}", y);
}
```

### Constantes

Las constantes siempre son inmutables y deben tener un tipo explícito:

```rust
const MAX_POINTS: u32 = 100_000;
```

### Shadowing

Puedes declarar una nueva variable con el mismo nombre que una anterior:

```rust
fn main() {
    let x = 5;
    let x = x + 1; // Shadowing
    let x = x * 2;
    println!("El valor de x es: {}", x); // 12
}
```

## 2. Tipos de Datos

### Tipos Escalares

**Enteros:**
- Con signo: i8, i16, i32, i64, i128, isize
- Sin signo: u8, u16, u32, u64, u128, usize

```rust
let a: i32 = 42;
let b: u8 = 255;
```

**Flotantes:**
```rust
let x: f32 = 3.14;
let y: f64 = 2.71828;
```

**Booleanos:**
```rust
let verdadero: bool = true;
let falso: bool = false;
```

**Caracteres:**
```rust
let c: char = 'z';
let emoji: char = '😎';
```

### Tipos Compuestos

**Tuplas:**
```rust
let tupla: (i32, f64, char) = (500, 6.4, 'j');
let (x, y, z) = tupla; // Desestructuración
let primero = tupla.0; // Acceso por índice
```

**Arrays:**
```rust
let arr: [i32; 5] = [1, 2, 3, 4, 5];
let primero = arr[0];
let repetido = [3; 5]; // [3, 3, 3, 3, 3]
```

## 3. Funciones

```rust
fn main() {
    saludar("Rust");
    let resultado = sumar(5, 3);
    println!("5 + 3 = {}", resultado);
}

fn saludar(nombre: &str) {
    println!("Hola, {}!", nombre);
}

fn sumar(a: i32, b: i32) -> i32 {
    a + b // Sin punto y coma (expresión)
}
```

### Expresiones vs Declaraciones

```rust
fn main() {
    let y = {
        let x = 3;
        x + 1 // Sin punto y coma, es una expresión
    };
    println!("El valor de y es: {}", y); // 4
}
```

## 4. Control de Flujo

### if/else

```rust
fn main() {
    let numero = 7;

    if numero < 5 {
        println!("Es menor que 5");
    } else if numero == 5 {
        println!("Es igual a 5");
    } else {
        println!("Es mayor que 5");
    }

    // if en una expresión
    let resultado = if numero % 2 == 0 { "par" } else { "impar" };
    println!("El número es {}", resultado);
}
```

### loop

```rust
fn main() {
    let mut contador = 0;

    let resultado = loop {
        contador += 1;

        if contador == 10 {
            break contador * 2;
        }
    };

    println!("El resultado es {}", resultado);
}
```

### while

```rust
fn main() {
    let mut numero = 3;

    while numero != 0 {
        println!("{}!", numero);
        numero -= 1;
    }

    println!("Despegue!");
}
```

### for

```rust
fn main() {
    // Iterar sobre un array
    let arr = [10, 20, 30, 40, 50];

    for elemento in arr {
        println!("El valor es: {}", elemento);
    }

    // Iterar sobre un rango
    for numero in 1..4 {
        println!("{}!", numero);
    }

    // Rango inverso
    for numero in (1..4).rev() {
        println!("{}!", numero);
    }
}
```

## Ejercicios

Completa los ejercicios en la carpeta `ejercicios/`:

1. `01-variables.rs` - Práctica con variables y mutabilidad
2. `02-tipos.rs` - Trabajar con diferentes tipos de datos
3. `03-funciones.rs` - Crear y usar funciones
4. `04-control-flujo.rs` - Estructuras de control

## Proyecto: Calculadora CLI

En la carpeta `proyecto-calculadora/` encontrarás el esqueleto de una calculadora de línea de comandos. Tu tarea es completarla implementando:

- Operaciones básicas: suma, resta, multiplicación, división
- Entrada de datos desde el usuario
- Validación de entrada
- Manejo de división por cero

## Recursos

- [The Rust Book - Chapter 3](https://doc.rust-lang.org/book/ch03-00-common-programming-concepts.html)
- [Rust by Example - Variables](https://doc.rust-lang.org/rust-by-example/variable_bindings.html)

## Siguiente Módulo

Una vez completes este módulo, continúa con [Módulo 2: Ownership y Borrowing](../modulo-2-ownership/README.md)
