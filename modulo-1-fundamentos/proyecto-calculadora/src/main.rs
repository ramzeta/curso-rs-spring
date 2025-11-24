// Proyecto: Calculadora CLI
// Implementa una calculadora interactiva de línea de comandos

use std::io;

fn main() {
    println!("=== Calculadora CLI ===");
    println!("Operaciones disponibles: suma, resta, multiplicacion, division, salir");

    loop {
        println!("\nSelecciona una operación:");

        // TODO 1: Lee la operación del usuario
        let mut operacion = String::new();
        // Tu código aquí

        let operacion = operacion.trim();

        // Salir del programa
        if operacion == "salir" {
            println!("Hasta luego!");
            break;
        }

        // TODO 2: Lee el primer número
        println!("Ingresa el primer número:");
        let mut primer_numero = String::new();
        // Tu código aquí

        // TODO 3: Convierte el string a número (f64)
        let primer_numero: f64 = match primer_numero.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Error: Ingresa un número válido");
                continue;
            }
        };

        // TODO 4: Lee el segundo número
        println!("Ingresa el segundo número:");
        let mut segundo_numero = String::new();
        // Tu código aquí

        // TODO 5: Convierte el string a número (f64)
        let segundo_numero: f64 = match segundo_numero.trim().parse() {
            // Tu código aquí
        };

        // TODO 6: Realiza la operación correspondiente
        let resultado = match operacion {
            "suma" => sumar(primer_numero, segundo_numero),
            "resta" => restar(primer_numero, segundo_numero),
            "multiplicacion" => multiplicar(primer_numero, segundo_numero),
            "division" => {
                // TODO 7: Maneja la división por cero
                if segundo_numero == 0.0 {
                    println!("Error: No se puede dividir por cero");
                    continue;
                }
                dividir(primer_numero, segundo_numero)
            }
            _ => {
                println!("Operación no válida");
                continue;
            }
        };

        println!("Resultado: {}", resultado);
    }
}

// TODO 8: Implementa la función suma
fn sumar(a: f64, b: f64) -> f64 {
    // Tu código aquí
}

// TODO 9: Implementa la función resta
fn restar(a: f64, b: f64) -> f64 {
    // Tu código aquí
}

// TODO 10: Implementa la función multiplicación
fn multiplicar(a: f64, b: f64) -> f64 {
    // Tu código aquí
}

// TODO 11: Implementa la función división
fn dividir(a: f64, b: f64) -> f64 {
    // Tu código aquí
}

// BONUS: Agregar más operaciones
// - Potencia
// - Raíz cuadrada
// - Módulo (resto)

/* SOLUCIÓN COMENTADA

use std::io;

fn main() {
    println!("=== Calculadora CLI ===");
    println!("Operaciones disponibles: suma, resta, multiplicacion, division, salir");

    loop {
        println!("\nSelecciona una operación:");

        let mut operacion = String::new();
        io::stdin()
            .read_line(&mut operacion)
            .expect("Error al leer la línea");

        let operacion = operacion.trim();

        if operacion == "salir" {
            println!("Hasta luego!");
            break;
        }

        println!("Ingresa el primer número:");
        let mut primer_numero = String::new();
        io::stdin()
            .read_line(&mut primer_numero)
            .expect("Error al leer la línea");

        let primer_numero: f64 = match primer_numero.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Error: Ingresa un número válido");
                continue;
            }
        };

        println!("Ingresa el segundo número:");
        let mut segundo_numero = String::new();
        io::stdin()
            .read_line(&mut segundo_numero)
            .expect("Error al leer la línea");

        let segundo_numero: f64 = match segundo_numero.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Error: Ingresa un número válido");
                continue;
            }
        };

        let resultado = match operacion {
            "suma" => sumar(primer_numero, segundo_numero),
            "resta" => restar(primer_numero, segundo_numero),
            "multiplicacion" => multiplicar(primer_numero, segundo_numero),
            "division" => {
                if segundo_numero == 0.0 {
                    println!("Error: No se puede dividir por cero");
                    continue;
                }
                dividir(primer_numero, segundo_numero)
            }
            _ => {
                println!("Operación no válida");
                continue;
            }
        };

        println!("Resultado: {}", resultado);
    }
}

fn sumar(a: f64, b: f64) -> f64 {
    a + b
}

fn restar(a: f64, b: f64) -> f64 {
    a - b
}

fn multiplicar(a: f64, b: f64) -> f64 {
    a * b
}

fn dividir(a: f64, b: f64) -> f64 {
    a / b
}

*/
