// Ejercicio 4: Control de Flujo
// Completa los ejercicios siguientes

fn main() {
    ejercicio_if();
    ejercicio_loop();
    ejercicio_while();
    ejercicio_for();
}

// TODO 1: Usa if/else para clasificar una nota
// 90-100: Excelente, 80-89: Bueno, 70-79: Regular, <70: Insuficiente
fn ejercicio_if() {
    let nota = 85;

    // Tu código aquí

    println!("--- Ejercicio IF completado ---");
}

// TODO 2: Usa loop para contar hasta 5 y devolver la suma
fn ejercicio_loop() {
    let mut contador = 0;
    let mut suma = 0;

    // Tu código aquí
    // Usa loop y break

    println!("La suma es: {}", suma);
    println!("--- Ejercicio LOOP completado ---");
}

// TODO 3: Usa while para imprimir números pares del 0 al 10
fn ejercicio_while() {
    let mut numero = 0;

    // Tu código aquí

    println!("--- Ejercicio WHILE completado ---");
}

// TODO 4: Usa for para:
// a) Iterar sobre un array de frutas e imprimirlas
// b) Imprimir números del 1 al 10
// c) Imprimir cuenta regresiva del 10 al 1
fn ejercicio_for() {
    // a) Array de frutas
    let frutas = ["manzana", "naranja", "plátano", "uva"];
    // Tu código aquí

    println!();

    // b) Números del 1 al 10
    // Tu código aquí

    println!();

    // c) Cuenta regresiva
    // Tu código aquí

    println!("--- Ejercicio FOR completado ---");
}

// TODO 5: DESAFÍO - FizzBuzz
// Imprime números del 1 al 30, pero:
// - Si es divisible por 3, imprime "Fizz"
// - Si es divisible por 5, imprime "Buzz"
// - Si es divisible por ambos, imprime "FizzBuzz"
// - Si no, imprime el número
fn fizzbuzz() {
    // Tu código aquí
}

// Solución comentada
/*
SOLUCIÓN:

fn ejercicio_if() {
    let nota = 85;

    if nota >= 90 {
        println!("Excelente");
    } else if nota >= 80 {
        println!("Bueno");
    } else if nota >= 70 {
        println!("Regular");
    } else {
        println!("Insuficiente");
    }

    println!("--- Ejercicio IF completado ---");
}

fn ejercicio_loop() {
    let mut contador = 0;
    let mut suma = 0;

    let resultado = loop {
        contador += 1;
        suma += contador;

        if contador == 5 {
            break suma;
        }
    };

    println!("La suma es: {}", resultado);
    println!("--- Ejercicio LOOP completado ---");
}

fn ejercicio_while() {
    let mut numero = 0;

    while numero <= 10 {
        if numero % 2 == 0 {
            println!("{}", numero);
        }
        numero += 1;
    }

    println!("--- Ejercicio WHILE completado ---");
}

fn ejercicio_for() {
    // a) Array de frutas
    let frutas = ["manzana", "naranja", "plátano", "uva"];
    for fruta in frutas {
        println!("Fruta: {}", fruta);
    }

    println!();

    // b) Números del 1 al 10
    for numero in 1..=10 {
        println!("{}", numero);
    }

    println!();

    // c) Cuenta regresiva
    for numero in (1..=10).rev() {
        println!("{}", numero);
    }
    println!("Despegue!");

    println!("--- Ejercicio FOR completado ---");
}

fn fizzbuzz() {
    for numero in 1..=30 {
        if numero % 15 == 0 {
            println!("FizzBuzz");
        } else if numero % 3 == 0 {
            println!("Fizz");
        } else if numero % 5 == 0 {
            println!("Buzz");
        } else {
            println!("{}", numero);
        }
    }
}
*/
