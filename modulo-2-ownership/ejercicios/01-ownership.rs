// Ejercicio 1: Ownership
// Corrige los errores de compilación en los siguientes ejercicios

fn main() {
    ejercicio_1();
    ejercicio_2();
    ejercicio_3();
    ejercicio_4();
}

// TODO 1: Arregla este código para que compile
fn ejercicio_1() {
    let s1 = String::from("hola");
    let s2 = s1;

    println!("{}, mundo!", s1); // Error: s1 se movió a s2
    println!("{}, mundo!", s2);
}

// TODO 2: Haz que esta función devuelva el String para poder usarlo después
fn ejercicio_2() {
    let s1 = String::from("hola");
    tomar_y_devolver(s1);
    println!("{}", s1); // Error: s1 se movió
}

fn tomar_y_devolver(s: String) {
    println!("{}", s);
}

// TODO 3: Implementa clone para hacer una copia profunda
fn ejercicio_3() {
    let s1 = String::from("hola");
    let s2 = s1; // Usa clone aquí

    println!("s1 = {}, s2 = {}", s1, s2);
}

// TODO 4: Arregla esta función para que tome ownership y devuelva el String modificado
fn ejercicio_4() {
    let s = String::from("hola");
    agregar_mundo(s);
    println!("{}", s); // Error: s se movió
}

fn agregar_mundo(s: String) {
    let s = s + " mundo";
    println!("{}", s);
}

// TODO 5: Completa esta función que toma ownership de dos Strings y los concatena
fn concatenar(s1: String, s2: String) -> String {
    // Tu código aquí
}

// Solución comentada
/*
SOLUCIÓN:

// Ejercicio 1 - Opción 1: usar clone
fn ejercicio_1() {
    let s1 = String::from("hola");
    let s2 = s1.clone();

    println!("{}, mundo!", s1);
    println!("{}, mundo!", s2);
}

// Ejercicio 1 - Opción 2: usar referencias (veremos más adelante)
fn ejercicio_1_v2() {
    let s1 = String::from("hola");
    let s2 = &s1;

    println!("{}, mundo!", s1);
    println!("{}, mundo!", s2);
}

// Ejercicio 2 - Devolver el String
fn ejercicio_2() {
    let s1 = String::from("hola");
    let s1 = tomar_y_devolver(s1);
    println!("{}", s1);
}

fn tomar_y_devolver(s: String) -> String {
    println!("{}", s);
    s // Devolver el String
}

// Ejercicio 3 - Usar clone
fn ejercicio_3() {
    let s1 = String::from("hola");
    let s2 = s1.clone();

    println!("s1 = {}, s2 = {}", s1, s2);
}

// Ejercicio 4 - Devolver el String modificado
fn ejercicio_4() {
    let s = String::from("hola");
    let s = agregar_mundo(s);
    println!("{}", s);
}

fn agregar_mundo(s: String) -> String {
    let s = s + " mundo";
    println!("{}", s);
    s
}

// Ejercicio 5 - Concatenar dos Strings
fn concatenar(s1: String, s2: String) -> String {
    format!("{} {}", s1, s2)
    // o también: s1 + " " + &s2
}
*/
