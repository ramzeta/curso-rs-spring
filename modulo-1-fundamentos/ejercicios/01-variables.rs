// Ejercicio 1: Variables y Mutabilidad
// Completa los ejercicios siguientes

fn main() {
    // TODO 1: Declara una variable inmutable llamada 'edad' con valor 25
    // Descomenta la siguiente línea y complétala
    // let edad = ___;

    // TODO 2: Intenta cambiar el valor de edad (esto debería dar error)
    // edad = 26;

    // TODO 3: Declara una variable mutable llamada 'puntos' con valor 0
    // let mut puntos = ___;

    // TODO 4: Incrementa puntos en 10
    // puntos = ___;

    // TODO 5: Usa shadowing para convertir una variable de string a su longitud
    // let nombre = String::from("Rust");
    // let nombre = ___;  // Pista: usa nombre.len()

    // TODO 6: Declara una constante llamada MAX_INTENTOS con valor 3
    // const MAX_INTENTOS: ___ = ___;

    println!("Ejercicio completado!");
}

// Solución comentada al final del archivo
/*
SOLUCIÓN:

fn main() {
    // TODO 1
    let edad = 25;

    // TODO 2 - Esto daría error si se descomenta
    // edad = 26;

    // TODO 3
    let mut puntos = 0;

    // TODO 4
    puntos = puntos + 10;
    // o también: puntos += 10;

    // TODO 5
    let nombre = String::from("Rust");
    let nombre = nombre.len();

    // TODO 6
    const MAX_INTENTOS: u32 = 3;

    println!("Edad: {}", edad);
    println!("Puntos: {}", puntos);
    println!("Longitud: {}", nombre);
    println!("Max intentos: {}", MAX_INTENTOS);
}
*/
