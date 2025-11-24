# Módulo 2: Ownership y Borrowing

## Objetivos de Aprendizaje

- Entender el sistema de ownership de Rust
- Aprender sobre referencias y borrowing
- Conocer las reglas de lifetime
- Trabajar con slices

## 1. El Sistema de Ownership

Ownership es la característica más única de Rust y permite garantizar seguridad de memoria sin un garbage collector.

### Reglas de Ownership

1. Cada valor en Rust tiene un owner (propietario)
2. Solo puede haber un owner a la vez
3. Cuando el owner sale del scope, el valor se elimina (drop)

```rust
fn main() {
    let s1 = String::from("hola"); // s1 es el owner
    let s2 = s1; // s1 se mueve a s2, s1 ya no es válido

    // println!("{}", s1); // Error! s1 ya no es válido
    println!("{}", s2); // OK
}
```

### Move vs Copy

Tipos simples implementan el trait `Copy`:

```rust
fn main() {
    let x = 5;
    let y = x; // Copia el valor
    println!("x = {}, y = {}", x, y); // Ambos son válidos
}
```

Tipos complejos se mueven:

```rust
fn main() {
    let s1 = String::from("hola");
    let s2 = s1; // Se mueve, no se copia

    // println!("{}", s1); // Error!
}
```

### Ownership y Funciones

```rust
fn main() {
    let s = String::from("hola");
    tomar_ownership(s); // s se mueve a la función

    // println!("{}", s); // Error! s ya no es válido

    let x = 5;
    hacer_copia(x); // x se copia
    println!("{}", x); // OK, x todavía es válido
}

fn tomar_ownership(texto: String) {
    println!("{}", texto);
} // texto se elimina aquí

fn hacer_copia(numero: i32) {
    println!("{}", numero);
}
```

## 2. Referencias y Borrowing

Las referencias permiten referirse a un valor sin tomar ownership.

### Referencias Inmutables

```rust
fn main() {
    let s1 = String::from("hola");
    let longitud = calcular_longitud(&s1); // Prestamos s1
    println!("La longitud de '{}' es {}.", s1, longitud); // s1 sigue siendo válido
}

fn calcular_longitud(s: &String) -> usize {
    s.len()
} // s sale del scope pero no tiene ownership, no se elimina
```

### Referencias Mutables

```rust
fn main() {
    let mut s = String::from("hola");
    cambiar(&mut s);
    println!("{}", s); // "hola, mundo"
}

fn cambiar(s: &mut String) {
    s.push_str(", mundo");
}
```

### Reglas de Borrowing

1. Puedes tener MÚLTIPLES referencias inmutables O una referencia mutable
2. Las referencias deben ser siempre válidas

```rust
fn main() {
    let mut s = String::from("hola");

    // OK: múltiples referencias inmutables
    let r1 = &s;
    let r2 = &s;
    println!("{} y {}", r1, r2);

    // OK: una referencia mutable (r1 y r2 ya no se usan)
    let r3 = &mut s;
    println!("{}", r3);

    // Error: no puedes tener ref mutable e inmutable al mismo tiempo
    // let r4 = &s;
    // let r5 = &mut s;
    // println!("{}, {}", r4, r5);
}
```

### Dangling References

Rust previene referencias colgantes (dangling references):

```rust
// Este código NO compila
fn dangle() -> &String {
    let s = String::from("hola");
    &s // Error! s se eliminará, pero estamos devolviendo una referencia a él
}

// Solución: devolver el String directamente
fn no_dangle() -> String {
    let s = String::from("hola");
    s // Transferir ownership
}
```

## 3. Slices

Las slices permiten referenciar una secuencia contigua de elementos en una colección.

### String Slices

```rust
fn main() {
    let s = String::from("hola mundo");

    let hola = &s[0..4];
    let mundo = &s[6..10];

    println!("{} {}", hola, mundo);

    // Sintaxis abreviada
    let slice1 = &s[0..2];  // desde inicio
    let slice2 = &s[..2];   // equivalente

    let len = s.len();
    let slice3 = &s[3..len]; // hasta el final
    let slice4 = &s[3..];    // equivalente

    let slice5 = &s[..];     // toda la cadena
}
```

### Ejemplo Práctico: Primera Palabra

```rust
fn primera_palabra(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn main() {
    let mut s = String::from("hola mundo");
    let palabra = primera_palabra(&s);

    println!("La primera palabra es: {}", palabra);

    // s.clear(); // Error! No podemos modificar s mientras palabra existe
}
```

### Array Slices

```rust
fn main() {
    let a = [1, 2, 3, 4, 5];
    let slice = &a[1..3];

    assert_eq!(slice, &[2, 3]);
}
```

## Ejercicios

Completa los ejercicios en la carpeta `ejercicios/`:

1. `01-ownership.rs` - Práctica con ownership
2. `02-referencias.rs` - Trabajar con referencias
3. `03-slices.rs` - Manipular slices

## Proyecto: Analizador de Texto

En la carpeta `proyecto-analizador/` encontrarás un analizador de texto que debe:

- Contar palabras en un texto
- Encontrar la palabra más larga
- Contar vocales y consonantes
- Buscar una palabra específica
- Todo usando referencias y slices de forma eficiente

## Recursos

- [The Rust Book - Chapter 4](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Rust by Example - Ownership](https://doc.rust-lang.org/rust-by-example/scope.html)

## Siguiente Módulo

Continúa con [Módulo 3: Structs y Enums](../modulo-3-structs-enums/README.md)
