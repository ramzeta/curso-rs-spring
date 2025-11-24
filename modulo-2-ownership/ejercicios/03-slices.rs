// Ejercicio 3: Slices
// Completa los ejercicios usando slices

fn main() {
    ejercicio_1();
    ejercicio_2();
    ejercicio_3();
    ejercicio_4();
}

// TODO 1: Implementa una función que devuelva la primera palabra de un string
fn ejercicio_1() {
    let s = String::from("hola mundo rust");
    let palabra = primera_palabra(/* parámetro */);

    println!("La primera palabra es: {}", palabra);
}

fn primera_palabra(/* parámetros */) -> &str {
    // Tu código aquí
    // Pista: itera sobre los bytes y encuentra el primer espacio
}

// TODO 2: Implementa una función que devuelva la última palabra
fn ejercicio_2() {
    let s = String::from("hola mundo rust");
    let palabra = ultima_palabra(/* parámetro */);

    println!("La última palabra es: {}", palabra);
}

fn ultima_palabra(/* parámetros */) -> &str {
    // Tu código aquí
}

// TODO 3: Crea una función que devuelva las primeras n palabras
fn ejercicio_3() {
    let s = String::from("hola mundo rust es genial");
    let palabras = primeras_n_palabras(/* parámetros */, 3);

    println!("Las primeras 3 palabras son: {}", palabras);
}

fn primeras_n_palabras(/* parámetros */) -> &str {
    // Tu código aquí
}

// TODO 4: Trabaja con slices de arrays
fn ejercicio_4() {
    let numeros = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // Obtén un slice de los primeros 5 números
    let primeros_cinco = /* Tu código */;

    // Obtén un slice de los últimos 3 números
    let ultimos_tres = /* Tu código */;

    // Obtén un slice del medio (índices 3 al 7)
    let medio = /* Tu código */;

    println!("Primeros cinco: {:?}", primeros_cinco);
    println!("Últimos tres: {:?}", ultimos_tres);
    println!("Medio: {:?}", medio);
}

// TODO 5: Implementa una función que calcule la suma de un slice de enteros
fn suma_slice(numeros: &[i32]) -> i32 {
    // Tu código aquí
}

// TODO 6: Implementa una función que encuentre el valor máximo en un slice
fn maximo_slice(numeros: &[i32]) -> Option<i32> {
    // Tu código aquí
    // Pista: devuelve None si el slice está vacío
}

// TODO 7: Implementa una función que invierta las palabras de una frase
// "hola mundo" -> "mundo hola"
fn invertir_palabras(s: &str) -> String {
    // Tu código aquí
    // Pista: usa split(), rev() y join()
}

// Solución comentada
/*
SOLUCIÓN:

fn ejercicio_1() {
    let s = String::from("hola mundo rust");
    let palabra = primera_palabra(&s);

    println!("La primera palabra es: {}", palabra);
}

fn primera_palabra(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i];
        }
    }

    &s[..]
}

fn ejercicio_2() {
    let s = String::from("hola mundo rust");
    let palabra = ultima_palabra(&s);

    println!("La última palabra es: {}", palabra);
}

fn ultima_palabra(s: &str) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate().rev() {
        if item == b' ' {
            return &s[i + 1..];
        }
    }

    &s[..]
}

fn ejercicio_3() {
    let s = String::from("hola mundo rust es genial");
    let palabras = primeras_n_palabras(&s, 3);

    println!("Las primeras 3 palabras son: {}", palabras);
}

fn primeras_n_palabras(s: &str, n: usize) -> &str {
    let mut contador = 0;
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            contador += 1;
            if contador == n {
                return &s[0..i];
            }
        }
    }

    &s[..]
}

fn ejercicio_4() {
    let numeros = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let primeros_cinco = &numeros[0..5];
    let ultimos_tres = &numeros[7..10];
    let medio = &numeros[3..8];

    println!("Primeros cinco: {:?}", primeros_cinco);
    println!("Últimos tres: {:?}", ultimos_tres);
    println!("Medio: {:?}", medio);
}

fn suma_slice(numeros: &[i32]) -> i32 {
    numeros.iter().sum()
}

fn maximo_slice(numeros: &[i32]) -> Option<i32> {
    numeros.iter().max().copied()
}

fn invertir_palabras(s: &str) -> String {
    s.split_whitespace()
        .rev()
        .collect::<Vec<&str>>()
        .join(" ")
}
*/
