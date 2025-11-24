// Ejercicio 2: Métodos
// Implementa métodos para las structs

struct Circulo {
    radio: f64,
}

impl Circulo {
    // TODO 1: Implementa el método area que calcula PI * radio^2
    fn area(&self) -> f64 {
        // Tu código aquí
    }

    // TODO 2: Implementa el método perimetro que calcula 2 * PI * radio
    fn perimetro(&self) -> f64 {
        // Tu código aquí
    }

    // TODO 3: Función asociada para crear un círculo
    fn nuevo(radio: f64) -> Circulo {
        // Tu código aquí
    }
}

struct Rectangulo {
    ancho: u32,
    alto: u32,
}

impl Rectangulo {
    // TODO 4: Implementa el método area
    fn area(&self) -> u32 {
        // Tu código aquí
    }

    // TODO 5: Implementa el método es_cuadrado
    fn es_cuadrado(&self) -> bool {
        // Tu código aquí
    }

    // TODO 6: Función asociada para crear un cuadrado
    fn cuadrado(tamano: u32) -> Rectangulo {
        // Tu código aquí
    }

    // TODO 7: Método que verifica si puede contener otro rectángulo
    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        // Tu código aquí
    }
}

fn main() {
    let circulo = Circulo::nuevo(5.0);
    println!("Área del círculo: {:.2}", circulo.area());
    println!("Perímetro del círculo: {:.2}", circulo.perimetro());

    let rect = Rectangulo { ancho: 30, alto: 50 };
    println!("Área del rectángulo: {}", rect.area());
    println!("¿Es cuadrado?: {}", rect.es_cuadrado());

    let cuadrado = Rectangulo::cuadrado(20);
    println!("¿Es cuadrado?: {}", cuadrado.es_cuadrado());

    let rect_pequeno = Rectangulo { ancho: 10, alto: 20 };
    println!("¿rect puede contener rect_pequeno?: {}", rect.puede_contener(&rect_pequeno));
}

/* SOLUCIÓN
use std::f64::consts::PI;

impl Circulo {
    fn area(&self) -> f64 {
        PI * self.radio * self.radio
    }

    fn perimetro(&self) -> f64 {
        2.0 * PI * self.radio
    }

    fn nuevo(radio: f64) -> Circulo {
        Circulo { radio }
    }
}

impl Rectangulo {
    fn area(&self) -> u32 {
        self.ancho * self.alto
    }

    fn es_cuadrado(&self) -> bool {
        self.ancho == self.alto
    }

    fn cuadrado(tamano: u32) -> Rectangulo {
        Rectangulo {
            ancho: tamano,
            alto: tamano,
        }
    }

    fn puede_contener(&self, otro: &Rectangulo) -> bool {
        self.ancho > otro.ancho && self.alto > otro.alto
    }
}
*/
