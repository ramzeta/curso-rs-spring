// Ejercicio 1: Structs
// Completa los ejercicios sobre structs

// TODO 1: Define una struct Persona con nombre, edad y email
struct Persona {
    // Tu código aquí
}

// TODO 2: Define una struct Rectangulo con ancho y alto
struct Rectangulo {
    // Tu código aquí
}

// TODO 3: Define un tuple struct Punto3D con coordenadas x, y, z
struct Punto3D(/* Tu código */);

fn main() {
    // TODO 4: Crea una instancia de Persona
    let persona = /* Tu código */;

    println!("Nombre: {}", persona.nombre);

    // TODO 5: Crea un Rectangulo y calcula su área
    let rect = /* Tu código */;
    let area = rect.ancho * rect.alto;
    println!("Área del rectángulo: {}", area);

    // TODO 6: Usa field init shorthand
    let nombre = String::from("Ana");
    let email = String::from("ana@example.com");
    let persona2 = crear_persona(nombre, email, 25);

    // TODO 7: Usa struct update syntax
    let persona3 = Persona {
        nombre: String::from("Carlos"),
        ..persona2
    };

    // TODO 8: Crea un Punto3D
    let punto = Punto3D(/* Tu código */);
    println!("Coordenadas: ({}, {}, {})", punto.0, punto.1, punto.2);
}

fn crear_persona(nombre: String, email: String, edad: u32) -> Persona {
    // TODO 9: Usa field init shorthand
    Persona {
        // Tu código
    }
}

/* SOLUCIÓN
struct Persona {
    nombre: String,
    edad: u32,
    email: String,
}

struct Rectangulo {
    ancho: u32,
    alto: u32,
}

struct Punto3D(f64, f64, f64);

fn main() {
    let persona = Persona {
        nombre: String::from("Juan"),
        edad: 30,
        email: String::from("juan@example.com"),
    };

    println!("Nombre: {}", persona.nombre);

    let rect = Rectangulo {
        ancho: 30,
        alto: 50,
    };
    let area = rect.ancho * rect.alto;
    println!("Área del rectángulo: {}", area);

    let nombre = String::from("Ana");
    let email = String::from("ana@example.com");
    let persona2 = crear_persona(nombre, email, 25);

    let persona3 = Persona {
        nombre: String::from("Carlos"),
        ..persona2
    };

    let punto = Punto3D(1.0, 2.0, 3.0);
    println!("Coordenadas: ({}, {}, {})", punto.0, punto.1, punto.2);
}

fn crear_persona(nombre: String, email: String, edad: u32) -> Persona {
    Persona {
        nombre,
        email,
        edad,
    }
}
*/
