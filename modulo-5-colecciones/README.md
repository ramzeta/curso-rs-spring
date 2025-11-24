# Módulo 5: Colecciones y Genéricos

## Objetivos de Aprendizaje

- Trabajar con Vec, HashMap, HashSet
- Entender y usar genéricos
- Implementar y usar traits
- Dominar iteradores

## 1. Vectores (Vec<T>)

```rust
fn main() {
    // Crear vector
    let mut v: Vec<i32> = Vec::new();
    let mut v2 = vec![1, 2, 3];

    // Agregar elementos
    v.push(1);
    v.push(2);

    // Acceder elementos
    let primero = &v[0];
    let segundo = v.get(1);

    // Iterar
    for elemento in &v {
        println!("{}", elemento);
    }

    // Modificar elementos
    for elemento in &mut v {
        *elemento += 50;
    }
}
```

## 2. HashMap<K, V>

```rust
use std::collections::HashMap;

fn main() {
    let mut puntuaciones = HashMap::new();

    puntuaciones.insert(String::from("Azul"), 10);
    puntuaciones.insert(String::from("Rojo"), 50);

    // Acceder
    let equipo = String::from("Azul");
    let puntuacion = puntuaciones.get(&equipo);

    // Iterar
    for (clave, valor) in &puntuaciones {
        println!("{}: {}", clave, valor);
    }

    // Actualizar
    puntuaciones.entry(String::from("Amarillo")).or_insert(50);

    // Actualizar basado en valor anterior
    let texto = "hola mundo hola";
    let mut mapa = HashMap::new();

    for palabra in texto.split_whitespace() {
        let contador = mapa.entry(palabra).or_insert(0);
        *contador += 1;
    }
}
```

## 3. HashSet<T>

```rust
use std::collections::HashSet;

fn main() {
    let mut set = HashSet::new();

    set.insert(1);
    set.insert(2);
    set.insert(2); // Duplicado, no se agrega

    // Verificar existencia
    if set.contains(&1) {
        println!("Contiene 1");
    }

    // Operaciones de conjuntos
    let set1: HashSet<_> = vec![1, 2, 3].into_iter().collect();
    let set2: HashSet<_> = vec![2, 3, 4].into_iter().collect();

    let union: HashSet<_> = set1.union(&set2).collect();
    let interseccion: HashSet<_> = set1.intersection(&set2).collect();
    let diferencia: HashSet<_> = set1.difference(&set2).collect();
}
```

## 4. Genéricos

```rust
// Función genérica
fn mas_grande<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

// Struct genérica
struct Punto<T> {
    x: T,
    y: T,
}

impl<T> Punto<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Enum genérico
enum Resultado<T, E> {
    Ok(T),
    Err(E),
}
```

## 5. Traits

```rust
trait Describible {
    fn describir(&self) -> String;
}

struct Persona {
    nombre: String,
    edad: u32,
}

impl Describible for Persona {
    fn describir(&self) -> String {
        format!("{} tiene {} años", self.nombre, self.edad)
    }
}

// Trait bounds
fn imprimir_descripcion<T: Describible>(item: T) {
    println!("{}", item.describir());
}

// Múltiples trait bounds
fn procesar<T: Describible + Clone>(item: T) {
    // ...
}
```

## 6. Iteradores

```rust
fn main() {
    let v = vec![1, 2, 3, 4, 5];

    // map
    let v2: Vec<_> = v.iter().map(|x| x * 2).collect();

    // filter
    let pares: Vec<_> = v.iter().filter(|x| *x % 2 == 0).collect();

    // fold
    let suma = v.iter().fold(0, |acc, x| acc + x);

    // chain
    let v3 = vec![6, 7, 8];
    let combinado: Vec<_> = v.iter().chain(v3.iter()).collect();

    // take y skip
    let primeros_tres: Vec<_> = v.iter().take(3).collect();
    let sin_primeros_dos: Vec<_> = v.iter().skip(2).collect();
}
```

## Proyecto: Sistema de Inventario

Implementa un sistema que:

- Usa HashMap para almacenar productos
- Usa Vec para historial de transacciones
- Implementa traits personalizados
- Usa iteradores para búsquedas y filtros

## Recursos

- [The Rust Book - Chapter 8](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [The Rust Book - Chapter 10](https://doc.rust-lang.org/book/ch10-00-generics.html)

## Siguiente Módulo

Continúa con [Módulo 6: Proyecto Final API REST](../modulo-6-proyecto-final/README.md)
