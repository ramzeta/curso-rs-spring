// Ejercicio 3: Funciones
// Completa las funciones siguientes

fn main() {
    // Prueba tus funciones aquí
    saludar();

    let suma = sumar(10, 20);
    println!("10 + 20 = {}", suma);

    let mayor = maximo(15, 8);
    println!("El mayor entre 15 y 8 es: {}", mayor);

    let es_par_resultado = es_par(42);
    println!("42 es par: {}", es_par_resultado);

    let celsius = 100.0;
    let fahrenheit = celsius_a_fahrenheit(celsius);
    println!("{}°C = {}°F", celsius, fahrenheit);
}

// TODO 1: Crea una función que imprima "Hola, mundo!"
fn saludar() {
    // Tu código aquí
}

// TODO 2: Crea una función que sume dos números y devuelva el resultado
fn sumar(a: i32, b: i32) -> i32 {
    // Tu código aquí
}

// TODO 3: Crea una función que devuelva el mayor de dos números
fn maximo(a: i32, b: i32) -> i32 {
    // Tu código aquí
    // Pista: usa if
}

// TODO 4: Crea una función que determine si un número es par
fn es_par(numero: i32) -> bool {
    // Tu código aquí
    // Pista: usa el operador %
}

// TODO 5: Crea una función que convierta grados Celsius a Fahrenheit
// Fórmula: F = C * 9/5 + 32
fn celsius_a_fahrenheit(celsius: f64) -> f64 {
    // Tu código aquí
}

// TODO 6: Crea una función que calcule el factorial de un número
// Factorial de 5 = 5 * 4 * 3 * 2 * 1 = 120
fn factorial(n: u32) -> u32 {
    // Tu código aquí
    // Pista: usa un loop o recursión
}

// Solución comentada
/*
SOLUCIÓN:

fn saludar() {
    println!("Hola, mundo!");
}

fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

fn maximo(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

fn es_par(numero: i32) -> bool {
    numero % 2 == 0
}

fn celsius_a_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn factorial(n: u32) -> u32 {
    if n <= 1 {
        1
    } else {
        n * factorial(n - 1)
    }

    // O con un loop:
    // let mut resultado = 1;
    // for i in 1..=n {
    //     resultado *= i;
    // }
    // resultado
}
*/
