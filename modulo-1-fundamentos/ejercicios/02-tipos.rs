// Ejercicio 2: Tipos de Datos
// Completa los ejercicios siguientes

fn main() {
    // TODO 1: Declara variables con diferentes tipos numéricos
    let entero_con_signo: i32 = ___; // Un número negativo
    let entero_sin_signo: u32 = ___; // Un número positivo
    let flotante: f64 = ___; // Un número decimal

    // TODO 2: Declara un booleano
    let es_rust_genial: bool = ___;

    // TODO 3: Declara un carácter (char)
    let letra: char = ___;

    // TODO 4: Crea una tupla con diferentes tipos
    let persona: (___, ___, ___) = ("Juan", 30, 1.75);

    // TODO 5: Desestructura la tupla
    let (___, ___, ___) = persona;

    // TODO 6: Accede al segundo elemento de la tupla usando índice
    let edad_persona = persona.___;

    // TODO 7: Crea un array de 5 números
    let numeros: [___; 5] = [1, 2, 3, 4, 5];

    // TODO 8: Accede al tercer elemento del array
    let tercer_numero = numeros[___];

    // TODO 9: Crea un array con 10 ceros usando sintaxis repetida
    let ceros = [___; 10];

    println!("Ejercicio completado!");
}

// Solución comentada
/*
SOLUCIÓN:

fn main() {
    // TODO 1
    let entero_con_signo: i32 = -42;
    let entero_sin_signo: u32 = 100;
    let flotante: f64 = 3.14;

    // TODO 2
    let es_rust_genial: bool = true;

    // TODO 3
    let letra: char = 'R';

    // TODO 4
    let persona: (&str, i32, f64) = ("Juan", 30, 1.75);

    // TODO 5
    let (nombre, edad, altura) = persona;

    // TODO 6
    let edad_persona = persona.1;

    // TODO 7
    let numeros: [i32; 5] = [1, 2, 3, 4, 5];

    // TODO 8
    let tercer_numero = numeros[2];

    // TODO 9
    let ceros = [0; 10];

    println!("Entero con signo: {}", entero_con_signo);
    println!("Entero sin signo: {}", entero_sin_signo);
    println!("Flotante: {}", flotante);
    println!("Booleano: {}", es_rust_genial);
    println!("Carácter: {}", letra);
    println!("Persona: {} tiene {} años y mide {} m", nombre, edad, altura);
    println!("Edad de persona: {}", edad_persona);
    println!("Tercer número: {}", tercer_numero);
    println!("Array de ceros: {:?}", ceros);
}
*/
