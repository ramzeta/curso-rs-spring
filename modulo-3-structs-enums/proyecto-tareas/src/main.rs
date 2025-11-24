// Proyecto: Sistema de Gestión de Tareas
// Implementa un sistema completo usando structs, enums y pattern matching

use std::io;

// TODO 1: Define el enum Estado
#[derive(Debug, Clone)]
enum Estado {
    Pendiente,
    EnProgreso,
    Completada,
}

// TODO 2: Define la struct Tarea
#[derive(Debug, Clone)]
struct Tarea {
    id: u32,
    titulo: String,
    descripcion: String,
    estado: Estado,
}

// TODO 3: Implementa métodos para Tarea
impl Tarea {
    // Constructor
    fn nueva(id: u32, titulo: String, descripcion: String) -> Tarea {
        // Tu código aquí
    }

    // Cambiar estado
    fn cambiar_estado(&mut self, nuevo_estado: Estado) {
        // Tu código aquí
    }

    // Mostrar información
    fn mostrar(&self) {
        // Tu código aquí
    }
}

// TODO 4: Define la struct GestorTareas
struct GestorTareas {
    tareas: Vec<Tarea>,
    proximo_id: u32,
}

// TODO 5: Implementa métodos para GestorTareas
impl GestorTareas {
    // Constructor
    fn nuevo() -> GestorTareas {
        // Tu código aquí
    }

    // Agregar tarea
    fn agregar_tarea(&mut self, titulo: String, descripcion: String) {
        // Tu código aquí
    }

    // Listar todas las tareas
    fn listar_tareas(&self) {
        // Tu código aquí
    }

    // Listar tareas por estado
    fn listar_por_estado(&self, estado: Estado) {
        // Tu código aquí
    }

    // Cambiar estado de una tarea
    fn cambiar_estado_tarea(&mut self, id: u32, nuevo_estado: Estado) -> Result<(), String> {
        // Tu código aquí
    }

    // Eliminar tarea
    fn eliminar_tarea(&mut self, id: u32) -> Result<(), String> {
        // Tu código aquí
    }
}

fn main() {
    let mut gestor = GestorTareas::nuevo();

    loop {
        mostrar_menu();

        let mut opcion = String::new();
        io::stdin()
            .read_line(&mut opcion)
            .expect("Error al leer la línea");

        let opcion = opcion.trim();

        match opcion {
            "1" => agregar_tarea_interactiva(&mut gestor),
            "2" => gestor.listar_tareas(),
            "3" => listar_por_estado_interactiva(&gestor),
            "4" => cambiar_estado_interactivo(&mut gestor),
            "5" => eliminar_tarea_interactiva(&mut gestor),
            "6" => {
                println!("Hasta luego!");
                break;
            }
            _ => println!("Opción no válida"),
        }

        println!("\nPresiona Enter para continuar...");
        let mut _pause = String::new();
        io::stdin().read_line(&mut _pause).unwrap();
    }
}

fn mostrar_menu() {
    println!("\n=== Sistema de Gestión de Tareas ===");
    println!("1. Agregar tarea");
    println!("2. Listar todas las tareas");
    println!("3. Listar tareas por estado");
    println!("4. Cambiar estado de tarea");
    println!("5. Eliminar tarea");
    println!("6. Salir");
    println!("Selecciona una opción:");
}

fn agregar_tarea_interactiva(gestor: &mut GestorTareas) {
    // TODO 6: Implementa esta función
    println!("Título de la tarea:");
    // Tu código aquí
}

fn listar_por_estado_interactiva(gestor: &GestorTareas) {
    // TODO 7: Implementa esta función
    println!("Selecciona el estado:");
    println!("1. Pendiente");
    println!("2. En Progreso");
    println!("3. Completada");
    // Tu código aquí
}

fn cambiar_estado_interactivo(gestor: &mut GestorTareas) {
    // TODO 8: Implementa esta función
    println!("ID de la tarea:");
    // Tu código aquí
}

fn eliminar_tarea_interactiva(gestor: &mut GestorTareas) {
    // TODO 9: Implementa esta función
    println!("ID de la tarea a eliminar:");
    // Tu código aquí
}

/* SOLUCIÓN COMENTADA

use std::io;

#[derive(Debug, Clone, PartialEq)]
enum Estado {
    Pendiente,
    EnProgreso,
    Completada,
}

impl Estado {
    fn como_str(&self) -> &str {
        match self {
            Estado::Pendiente => "Pendiente",
            Estado::EnProgreso => "En Progreso",
            Estado::Completada => "Completada",
        }
    }
}

#[derive(Debug, Clone)]
struct Tarea {
    id: u32,
    titulo: String,
    descripcion: String,
    estado: Estado,
}

impl Tarea {
    fn nueva(id: u32, titulo: String, descripcion: String) -> Tarea {
        Tarea {
            id,
            titulo,
            descripcion,
            estado: Estado::Pendiente,
        }
    }

    fn cambiar_estado(&mut self, nuevo_estado: Estado) {
        self.estado = nuevo_estado;
    }

    fn mostrar(&self) {
        println!("ID: {} | {} | {}", self.id, self.estado.como_str(), self.titulo);
        println!("  Descripción: {}", self.descripcion);
    }
}

struct GestorTareas {
    tareas: Vec<Tarea>,
    proximo_id: u32,
}

impl GestorTareas {
    fn nuevo() -> GestorTareas {
        GestorTareas {
            tareas: Vec::new(),
            proximo_id: 1,
        }
    }

    fn agregar_tarea(&mut self, titulo: String, descripcion: String) {
        let tarea = Tarea::nueva(self.proximo_id, titulo, descripcion);
        self.tareas.push(tarea);
        println!("Tarea #{} agregada exitosamente!", self.proximo_id);
        self.proximo_id += 1;
    }

    fn listar_tareas(&self) {
        if self.tareas.is_empty() {
            println!("No hay tareas");
            return;
        }

        println!("\n--- Todas las Tareas ---");
        for tarea in &self.tareas {
            tarea.mostrar();
            println!();
        }
    }

    fn listar_por_estado(&self, estado: Estado) {
        let tareas_filtradas: Vec<&Tarea> = self.tareas
            .iter()
            .filter(|t| t.estado == estado)
            .collect();

        if tareas_filtradas.is_empty() {
            println!("No hay tareas con estado: {}", estado.como_str());
            return;
        }

        println!("\n--- Tareas {} ---", estado.como_str());
        for tarea in tareas_filtradas {
            tarea.mostrar();
            println!();
        }
    }

    fn cambiar_estado_tarea(&mut self, id: u32, nuevo_estado: Estado) -> Result<(), String> {
        for tarea in &mut self.tareas {
            if tarea.id == id {
                tarea.cambiar_estado(nuevo_estado);
                return Ok(());
            }
        }
        Err(format!("Tarea con ID {} no encontrada", id))
    }

    fn eliminar_tarea(&mut self, id: u32) -> Result<(), String> {
        let posicion = self.tareas.iter().position(|t| t.id == id);

        match posicion {
            Some(pos) => {
                self.tareas.remove(pos);
                Ok(())
            }
            None => Err(format!("Tarea con ID {} no encontrada", id)),
        }
    }
}

fn agregar_tarea_interactiva(gestor: &mut GestorTareas) {
    println!("Título de la tarea:");
    let mut titulo = String::new();
    io::stdin().read_line(&mut titulo).unwrap();

    println!("Descripción de la tarea:");
    let mut descripcion = String::new();
    io::stdin().read_line(&mut descripcion).unwrap();

    gestor.agregar_tarea(titulo.trim().to_string(), descripcion.trim().to_string());
}

fn listar_por_estado_interactiva(gestor: &GestorTareas) {
    println!("Selecciona el estado:");
    println!("1. Pendiente");
    println!("2. En Progreso");
    println!("3. Completada");

    let mut opcion = String::new();
    io::stdin().read_line(&mut opcion).unwrap();

    let estado = match opcion.trim() {
        "1" => Estado::Pendiente,
        "2" => Estado::EnProgreso,
        "3" => Estado::Completada,
        _ => {
            println!("Opción no válida");
            return;
        }
    };

    gestor.listar_por_estado(estado);
}

fn cambiar_estado_interactivo(gestor: &mut GestorTareas) {
    println!("ID de la tarea:");
    let mut id_str = String::new();
    io::stdin().read_line(&mut id_str).unwrap();

    let id: u32 = match id_str.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("ID no válido");
            return;
        }
    };

    println!("Nuevo estado:");
    println!("1. Pendiente");
    println!("2. En Progreso");
    println!("3. Completada");

    let mut opcion = String::new();
    io::stdin().read_line(&mut opcion).unwrap();

    let estado = match opcion.trim() {
        "1" => Estado::Pendiente,
        "2" => Estado::EnProgreso,
        "3" => Estado::Completada,
        _ => {
            println!("Opción no válida");
            return;
        }
    };

    match gestor.cambiar_estado_tarea(id, estado) {
        Ok(_) => println!("Estado actualizado exitosamente"),
        Err(e) => println!("Error: {}", e),
    }
}

fn eliminar_tarea_interactiva(gestor: &mut GestorTareas) {
    println!("ID de la tarea a eliminar:");
    let mut id_str = String::new();
    io::stdin().read_line(&mut id_str).unwrap();

    let id: u32 = match id_str.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("ID no válido");
            return;
        }
    };

    match gestor.eliminar_tarea(id) {
        Ok(_) => println!("Tarea eliminada exitosamente"),
        Err(e) => println!("Error: {}", e),
    }
}
*/
