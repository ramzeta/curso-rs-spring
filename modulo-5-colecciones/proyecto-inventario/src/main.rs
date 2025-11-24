// Proyecto: Sistema de Inventario
// Sistema completo usando colecciones, genéricos y traits

use std::collections::HashMap;
use std::io;

// Trait para items que se pueden describir
trait Describible {
    fn describir(&self) -> String;
}

// Trait para items con precio
trait Valorable {
    fn precio(&self) -> f64;
    fn precio_con_impuesto(&self) -> f64 {
        self.precio() * 1.21 // IVA 21%
    }
}

#[derive(Debug, Clone)]
struct Producto {
    id: u32,
    nombre: String,
    precio: f64,
    cantidad: u32,
    categoria: String,
}

impl Producto {
    fn nuevo(id: u32, nombre: String, precio: f64, cantidad: u32, categoria: String) -> Self {
        Producto {
            id,
            nombre,
            precio,
            cantidad,
            categoria,
        }
    }

    fn valor_total(&self) -> f64 {
        self.precio * self.cantidad as f64
    }
}

impl Describible for Producto {
    fn describir(&self) -> String {
        format!(
            "ID: {} | {} | ${:.2} | Stock: {} | Categoría: {}",
            self.id, self.nombre, self.precio, self.cantidad, self.categoria
        )
    }
}

impl Valorable for Producto {
    fn precio(&self) -> f64 {
        self.precio
    }
}

#[derive(Debug, Clone)]
enum TipoTransaccion {
    Entrada,
    Salida,
}

#[derive(Debug, Clone)]
struct Transaccion {
    producto_id: u32,
    tipo: TipoTransaccion,
    cantidad: u32,
    fecha: String,
}

struct Inventario {
    productos: HashMap<u32, Producto>,
    historial: Vec<Transaccion>,
    proximo_id: u32,
}

impl Inventario {
    fn nuevo() -> Self {
        Inventario {
            productos: HashMap::new(),
            historial: Vec::new(),
            proximo_id: 1,
        }
    }

    fn agregar_producto(&mut self, nombre: String, precio: f64, cantidad: u32, categoria: String) {
        let producto = Producto::nuevo(self.proximo_id, nombre, precio, cantidad, categoria);
        self.productos.insert(self.proximo_id, producto);

        let transaccion = Transaccion {
            producto_id: self.proximo_id,
            tipo: TipoTransaccion::Entrada,
            cantidad,
            fecha: "2024-01-01".to_string(), // Simplificado
        };
        self.historial.push(transaccion);

        println!("Producto agregado con ID: {}", self.proximo_id);
        self.proximo_id += 1;
    }

    fn listar_productos(&self) {
        if self.productos.is_empty() {
            println!("No hay productos en el inventario");
            return;
        }

        println!("\n--- Inventario ---");
        for producto in self.productos.values() {
            println!("{}", producto.describir());
        }
    }

    fn buscar_por_categoria(&self, categoria: &str) {
        let productos: Vec<_> = self.productos
            .values()
            .filter(|p| p.categoria.to_lowercase() == categoria.to_lowercase())
            .collect();

        if productos.is_empty() {
            println!("No hay productos en la categoría: {}", categoria);
            return;
        }

        println!("\n--- Productos en categoría: {} ---", categoria);
        for producto in productos {
            println!("{}", producto.describir());
        }
    }

    fn productos_bajo_stock(&self, minimo: u32) {
        let productos: Vec<_> = self.productos
            .values()
            .filter(|p| p.cantidad < minimo)
            .collect();

        if productos.is_empty() {
            println!("Todos los productos tienen stock suficiente");
            return;
        }

        println!("\n--- Productos con stock bajo ---");
        for producto in productos {
            println!("{}", producto.describir());
        }
    }

    fn valor_total_inventario(&self) -> f64 {
        self.productos
            .values()
            .map(|p| p.valor_total())
            .sum()
    }

    fn actualizar_stock(&mut self, id: u32, cantidad: i32) -> Result<(), String> {
        if let Some(producto) = self.productos.get_mut(&id) {
            let nueva_cantidad = producto.cantidad as i32 + cantidad;

            if nueva_cantidad < 0 {
                return Err("Stock insuficiente".to_string());
            }

            producto.cantidad = nueva_cantidad as u32;

            let transaccion = Transaccion {
                producto_id: id,
                tipo: if cantidad > 0 { TipoTransaccion::Entrada } else { TipoTransaccion::Salida },
                cantidad: cantidad.abs() as u32,
                fecha: "2024-01-01".to_string(),
            };
            self.historial.push(transaccion);

            Ok(())
        } else {
            Err(format!("Producto con ID {} no encontrado", id))
        }
    }

    fn categorias_disponibles(&self) -> Vec<String> {
        let mut categorias: Vec<_> = self.productos
            .values()
            .map(|p| p.categoria.clone())
            .collect();
        categorias.sort();
        categorias.dedup();
        categorias
    }
}

fn main() {
    let mut inventario = Inventario::nuevo();

    // Datos de prueba
    inventario.agregar_producto(
        "Laptop".to_string(),
        999.99,
        10,
        "Electrónica".to_string(),
    );
    inventario.agregar_producto(
        "Mouse".to_string(),
        25.50,
        50,
        "Electrónica".to_string(),
    );
    inventario.agregar_producto(
        "Escritorio".to_string(),
        299.99,
        5,
        "Muebles".to_string(),
    );
    inventario.agregar_producto(
        "Silla".to_string(),
        150.00,
        3,
        "Muebles".to_string(),
    );

    loop {
        println!("\n=== Sistema de Inventario ===");
        println!("1. Listar productos");
        println!("2. Buscar por categoría");
        println!("3. Productos con stock bajo");
        println!("4. Valor total del inventario");
        println!("5. Actualizar stock");
        println!("6. Categorías disponibles");
        println!("7. Salir");

        let mut opcion = String::new();
        io::stdin().read_line(&mut opcion).unwrap();

        match opcion.trim() {
            "1" => inventario.listar_productos(),
            "2" => {
                println!("Ingresa la categoría:");
                let mut categoria = String::new();
                io::stdin().read_line(&mut categoria).unwrap();
                inventario.buscar_por_categoria(categoria.trim());
            }
            "3" => inventario.productos_bajo_stock(10),
            "4" => {
                let valor = inventario.valor_total_inventario();
                println!("Valor total del inventario: ${:.2}", valor);
            }
            "5" => {
                println!("ID del producto:");
                let mut id_str = String::new();
                io::stdin().read_line(&mut id_str).unwrap();
                let id: u32 = id_str.trim().parse().unwrap_or(0);

                println!("Cantidad (+ para agregar, - para restar):");
                let mut cant_str = String::new();
                io::stdin().read_line(&mut cant_str).unwrap();
                let cantidad: i32 = cant_str.trim().parse().unwrap_or(0);

                match inventario.actualizar_stock(id, cantidad) {
                    Ok(_) => println!("Stock actualizado"),
                    Err(e) => println!("Error: {}", e),
                }
            }
            "6" => {
                let categorias = inventario.categorias_disponibles();
                println!("\nCategorías: {:?}", categorias);
            }
            "7" => break,
            _ => println!("Opción no válida"),
        }
    }
}
