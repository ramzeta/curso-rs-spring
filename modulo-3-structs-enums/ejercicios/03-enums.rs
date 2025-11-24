// Ejercicio 3: Enums
// Trabaja con enums y pattern matching

// TODO 1: Define un enum DiaSemana con todos los días
enum DiaSemana {
    // Tu código aquí
}

// TODO 2: Define un enum Operacion con Suma, Resta, Multiplicacion, Division
// Cada variante debe contener dos valores f64
enum Operacion {
    // Tu código aquí
}

// TODO 3: Define un enum EstadoPedido
enum EstadoPedido {
    Pendiente,
    Procesando,
    Enviado { codigo_seguimiento: String },
    Entregado,
    Cancelado { razon: String },
}

fn main() {
    // TODO 4: Usa el enum DiaSemana
    let dia = DiaSemana::Lunes;
    println!("Es fin de semana: {}", es_fin_de_semana(dia));

    // TODO 5: Usa el enum Operacion
    let suma = Operacion::Suma(10.0, 5.0);
    println!("Resultado: {}", calcular(suma));

    // TODO 6: Usa el enum EstadoPedido
    let pedido1 = EstadoPedido::Pendiente;
    procesar_pedido(pedido1);

    let pedido2 = EstadoPedido::Enviado {
        codigo_seguimiento: String::from("ABC123"),
    };
    procesar_pedido(pedido2);

    let pedido3 = EstadoPedido::Cancelado {
        razon: String::from("Producto agotado"),
    };
    procesar_pedido(pedido3);
}

// TODO 7: Implementa esta función usando match
fn es_fin_de_semana(dia: DiaSemana) -> bool {
    // Tu código aquí
}

// TODO 8: Implementa esta función usando match
fn calcular(operacion: Operacion) -> f64 {
    // Tu código aquí
}

// TODO 9: Implementa esta función usando match
fn procesar_pedido(estado: EstadoPedido) {
    // Tu código aquí
    // Imprime un mensaje diferente para cada estado
}

/* SOLUCIÓN
enum DiaSemana {
    Lunes,
    Martes,
    Miercoles,
    Jueves,
    Viernes,
    Sabado,
    Domingo,
}

enum Operacion {
    Suma(f64, f64),
    Resta(f64, f64),
    Multiplicacion(f64, f64),
    Division(f64, f64),
}

enum EstadoPedido {
    Pendiente,
    Procesando,
    Enviado { codigo_seguimiento: String },
    Entregado,
    Cancelado { razon: String },
}

fn es_fin_de_semana(dia: DiaSemana) -> bool {
    match dia {
        DiaSemana::Sabado | DiaSemana::Domingo => true,
        _ => false,
    }
}

fn calcular(operacion: Operacion) -> f64 {
    match operacion {
        Operacion::Suma(a, b) => a + b,
        Operacion::Resta(a, b) => a - b,
        Operacion::Multiplicacion(a, b) => a * b,
        Operacion::Division(a, b) => {
            if b != 0.0 {
                a / b
            } else {
                0.0
            }
        }
    }
}

fn procesar_pedido(estado: EstadoPedido) {
    match estado {
        EstadoPedido::Pendiente => println!("Pedido pendiente de procesamiento"),
        EstadoPedido::Procesando => println!("Pedido en procesamiento"),
        EstadoPedido::Enviado { codigo_seguimiento } => {
            println!("Pedido enviado. Código de seguimiento: {}", codigo_seguimiento)
        }
        EstadoPedido::Entregado => println!("Pedido entregado"),
        EstadoPedido::Cancelado { razon } => {
            println!("Pedido cancelado. Razón: {}", razon)
        }
    }
}
*/
