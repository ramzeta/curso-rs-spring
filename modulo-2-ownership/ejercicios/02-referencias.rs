// Ejercicio 2: Referencias y Borrowing
// Completa los ejercicios usando referencias

fn main() {
    ejercicio_1();
    ejercicio_2();
    ejercicio_3();
    ejercicio_4();
}

// TODO 1: Modifica esta función para usar referencias en lugar de tomar ownership
fn ejercicio_1() {
    let s1 = String::from("hola");
    let len = calcular_longitud(s1);

    // println!("La longitud de '{}' es {}.", s1, len); // Error: s1 se movió
}

fn calcular_longitud(s: String) -> usize {
    s.len()
}

// TODO 2: Implementa una función que modifique un String usando una referencia mutable
fn ejercicio_2() {
    let mut s = String::from("hola");

    // Implementa la función agregar_exclamacion
    agregar_exclamacion(/* parámetros */);

    println!("{}", s); // Debe imprimir "hola!"
}

fn agregar_exclamacion(/* parámetros */) {
    // Tu código aquí
}

// TODO 3: Arregla los errores de borrowing
fn ejercicio_3() {
    let mut s = String::from("hola");

    let r1 = &s;
    let r2 = &s;
    let r3 = &mut s; // Error: no puedes tener ref mutable mientras hay inmutables

    println!("{}, {}, and {}", r1, r2, r3);
}

// TODO 4: Crea una función que cuente las vocales en un string
// Usa referencias inmutables
fn ejercicio_4() {
    let texto = String::from("hola mundo");
    let cantidad = contar_vocales(/* parámetro */);

    println!("El texto '{}' tiene {} vocales", texto, cantidad);
}

fn contar_vocales(/* parámetros */) -> usize {
    // Tu código aquí
    // Pista: itera sobre los caracteres y cuenta 'a', 'e', 'i', 'o', 'u'
}

// TODO 5: Implementa una función que capitalize el primer carácter de un String
fn capitalizar(s: &mut String) {
    // Tu código aquí
    // Pista: convierte a minúsculas primero, luego capitaliza el primer char
}

// TODO 6: Crea una función que verifique si un String contiene otra subcadena
fn contiene(texto: &str, buscar: &str) -> bool {
    // Tu código aquí
}

// Solución comentada
/*
SOLUCIÓN:

fn ejercicio_1() {
    let s1 = String::from("hola");
    let len = calcular_longitud(&s1);

    println!("La longitud de '{}' es {}.", s1, len);
}

fn calcular_longitud(s: &String) -> usize {
    s.len()
}

fn ejercicio_2() {
    let mut s = String::from("hola");
    agregar_exclamacion(&mut s);
    println!("{}", s);
}

fn agregar_exclamacion(s: &mut String) {
    s.push('!');
}

fn ejercicio_3() {
    let mut s = String::from("hola");

    let r1 = &s;
    let r2 = &s;
    println!("{} and {}", r1, r2);
    // r1 y r2 ya no se usan después de esto

    let r3 = &mut s; // Ahora está OK
    println!("{}", r3);
}

fn ejercicio_4() {
    let texto = String::from("hola mundo");
    let cantidad = contar_vocales(&texto);

    println!("El texto '{}' tiene {} vocales", texto, cantidad);
}

fn contar_vocales(s: &String) -> usize {
    let vocales = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U'];
    s.chars().filter(|c| vocales.contains(c)).count()
}

fn capitalizar(s: &mut String) {
    if let Some(primer_char) = s.chars().next() {
        let resto = s.split_off(1);
        s.clear();
        s.push(primer_char.to_uppercase().next().unwrap());
        s.push_str(&resto);
    }
}

fn contiene(texto: &str, buscar: &str) -> bool {
    texto.contains(buscar)
}
*/
