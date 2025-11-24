// Ejercicio 4: Pattern Matching con Option y Result

fn main() {
    ejercicio_option();
    ejercicio_result();
    ejercicio_if_let();
}

// TODO 1: Trabaja con Option
fn ejercicio_option() {
    let numeros = vec![1, 2, 3, 4, 5];

    // Implementa buscar_numero que devuelve Option<usize>
    let resultado = buscar_numero(&numeros, 3);

    match resultado {
        Some(indice) => println!("Número encontrado en índice: {}", indice),
        None => println!("Número no encontrado"),
    }

    // Usa unwrap_or para proporcionar un valor por defecto
    let indice = resultado.unwrap_or(999);
    println!("Índice: {}", indice);
}

// TODO 2: Implementa esta función que busca un número y devuelve su índice
fn buscar_numero(numeros: &[i32], objetivo: i32) -> Option<usize> {
    // Tu código aquí
}

// TODO 3: Trabaja con Result
fn ejercicio_result() {
    let resultado = dividir(10.0, 2.0);

    match resultado {
        Ok(valor) => println!("Resultado: {}", valor),
        Err(mensaje) => println!("Error: {}", mensaje),
    }

    // Intenta dividir por cero
    let resultado2 = dividir(10.0, 0.0);

    match resultado2 {
        Ok(valor) => println!("Resultado: {}", valor),
        Err(mensaje) => println!("Error: {}", mensaje),
    }
}

// TODO 4: Implementa una función que devuelve Result<f64, String>
fn dividir(numerador: f64, denominador: f64) -> Result<f64, String> {
    // Tu código aquí
    // Devuelve Err si denominador es 0
}

// TODO 5: Usa if let
fn ejercicio_if_let() {
    let numero = Some(7);

    // Usa if let en lugar de match
    if let Some(valor) = numero {
        println!("El número es: {}", valor);
    }

    let resultado: Result<i32, &str> = Ok(42);

    // Usa if let con Result
    if let Ok(valor) = resultado {
        println!("El valor es: {}", valor);
    }
}

// TODO 6: Implementa una función que parsea un string a número
fn parsear_numero(s: &str) -> Result<i32, String> {
    // Tu código aquí
    // Usa s.parse::<i32>() y maneja el error
}

// TODO 7: DESAFÍO - Implementa una calculadora que devuelve Result
fn calculadora(operacion: &str, a: f64, b: f64) -> Result<f64, String> {
    // Tu código aquí
    // Soporta "+", "-", "*", "/"
    // Devuelve error para operación inválida o división por cero
}

/* SOLUCIÓN
fn buscar_numero(numeros: &[i32], objetivo: i32) -> Option<usize> {
    for (i, &num) in numeros.iter().enumerate() {
        if num == objetivo {
            return Some(i);
        }
    }
    None
}

fn dividir(numerador: f64, denominador: f64) -> Result<f64, String> {
    if denominador == 0.0 {
        Err(String::from("No se puede dividir por cero"))
    } else {
        Ok(numerador / denominador)
    }
}

fn parsear_numero(s: &str) -> Result<i32, String> {
    match s.parse::<i32>() {
        Ok(num) => Ok(num),
        Err(_) => Err(format!("'{}' no es un número válido", s)),
    }
}

fn calculadora(operacion: &str, a: f64, b: f64) -> Result<f64, String> {
    match operacion {
        "+" => Ok(a + b),
        "-" => Ok(a - b),
        "*" => Ok(a * b),
        "/" => {
            if b == 0.0 {
                Err(String::from("No se puede dividir por cero"))
            } else {
                Ok(a / b)
            }
        }
        _ => Err(format!("Operación no válida: {}", operacion)),
    }
}
*/
