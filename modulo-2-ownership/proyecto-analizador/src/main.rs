// Proyecto: Analizador de Texto
// Implementa un analizador de texto usando ownership, referencias y slices

use std::io;

fn main() {
    println!("=== Analizador de Texto ===");

    // Solicitar texto al usuario
    println!("Ingresa un texto para analizar:");
    let mut texto = String::new();
    io::stdin()
        .read_line(&mut texto)
        .expect("Error al leer la línea");

    let texto = texto.trim();

    // Realizar análisis
    println!("\n--- Resultados del Análisis ---");

    // TODO 1: Implementa contar_palabras
    let num_palabras = contar_palabras(texto);
    println!("Cantidad de palabras: {}", num_palabras);

    // TODO 2: Implementa palabra_mas_larga
    if let Some(palabra) = palabra_mas_larga(texto) {
        println!("Palabra más larga: {} ({} caracteres)", palabra, palabra.len());
    }

    // TODO 3: Implementa contar_vocales
    let num_vocales = contar_vocales(texto);
    println!("Cantidad de vocales: {}", num_vocales);

    // TODO 4: Implementa contar_consonantes
    let num_consonantes = contar_consonantes(texto);
    println!("Cantidad de consonantes: {}", num_consonantes);

    // TODO 5: Implementa buscar_palabra
    println!("\n¿Qué palabra quieres buscar?");
    let mut buscar = String::new();
    io::stdin()
        .read_line(&mut buscar)
        .expect("Error al leer la línea");

    let buscar = buscar.trim();
    if buscar_palabra(texto, buscar) {
        println!("La palabra '{}' fue encontrada", buscar);
    } else {
        println!("La palabra '{}' no fue encontrada", buscar);
    }

    // TODO 6: Implementa contar_ocurrencias
    let ocurrencias = contar_ocurrencias(texto, buscar);
    println!("La palabra '{}' aparece {} veces", buscar, ocurrencias);
}

// TODO 1: Cuenta el número de palabras en el texto
// Pista: usa split_whitespace()
fn contar_palabras(texto: &str) -> usize {
    // Tu código aquí
}

// TODO 2: Encuentra la palabra más larga
// Devuelve Option<&str> porque el texto podría estar vacío
fn palabra_mas_larga(texto: &str) -> Option<&str> {
    // Tu código aquí
}

// TODO 3: Cuenta el número de vocales
fn contar_vocales(texto: &str) -> usize {
    // Tu código aquí
}

// TODO 4: Cuenta el número de consonantes
fn contar_consonantes(texto: &str) -> usize {
    // Tu código aquí
}

// TODO 5: Verifica si una palabra existe en el texto
fn buscar_palabra(texto: &str, palabra: &str) -> bool {
    // Tu código aquí
}

// TODO 6: Cuenta cuántas veces aparece una palabra
fn contar_ocurrencias(texto: &str, palabra: &str) -> usize {
    // Tu código aquí
}

// BONUS: Funciones adicionales para implementar
// - promedio_longitud_palabras: calcula la longitud promedio de las palabras
// - palabras_unicas: devuelve un Vec con palabras que aparecen solo una vez
// - invertir_texto: invierte el orden de las palabras
// - palindromo: verifica si el texto es un palíndromo

/* SOLUCIÓN COMENTADA

use std::io;

fn main() {
    println!("=== Analizador de Texto ===");

    println!("Ingresa un texto para analizar:");
    let mut texto = String::new();
    io::stdin()
        .read_line(&mut texto)
        .expect("Error al leer la línea");

    let texto = texto.trim();

    println!("\n--- Resultados del Análisis ---");

    let num_palabras = contar_palabras(texto);
    println!("Cantidad de palabras: {}", num_palabras);

    if let Some(palabra) = palabra_mas_larga(texto) {
        println!("Palabra más larga: {} ({} caracteres)", palabra, palabra.len());
    }

    let num_vocales = contar_vocales(texto);
    println!("Cantidad de vocales: {}", num_vocales);

    let num_consonantes = contar_consonantes(texto);
    println!("Cantidad de consonantes: {}", num_consonantes);

    println!("\n¿Qué palabra quieres buscar?");
    let mut buscar = String::new();
    io::stdin()
        .read_line(&mut buscar)
        .expect("Error al leer la línea");

    let buscar = buscar.trim();
    if buscar_palabra(texto, buscar) {
        println!("La palabra '{}' fue encontrada", buscar);
    } else {
        println!("La palabra '{}' no fue encontrada", buscar);
    }

    let ocurrencias = contar_ocurrencias(texto, buscar);
    println!("La palabra '{}' aparece {} veces", buscar, ocurrencias);
}

fn contar_palabras(texto: &str) -> usize {
    texto.split_whitespace().count()
}

fn palabra_mas_larga(texto: &str) -> Option<&str> {
    texto
        .split_whitespace()
        .max_by_key(|palabra| palabra.len())
}

fn contar_vocales(texto: &str) -> usize {
    let vocales = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U', 'á', 'é', 'í', 'ó', 'ú'];
    texto.chars().filter(|c| vocales.contains(c)).count()
}

fn contar_consonantes(texto: &str) -> usize {
    texto
        .chars()
        .filter(|c| c.is_alphabetic() && !es_vocal(*c))
        .count()
}

fn es_vocal(c: char) -> bool {
    let vocales = ['a', 'e', 'i', 'o', 'u', 'A', 'E', 'I', 'O', 'U', 'á', 'é', 'í', 'ó', 'ú'];
    vocales.contains(&c)
}

fn buscar_palabra(texto: &str, palabra: &str) -> bool {
    texto
        .split_whitespace()
        .any(|p| p.to_lowercase() == palabra.to_lowercase())
}

fn contar_ocurrencias(texto: &str, palabra: &str) -> usize {
    texto
        .split_whitespace()
        .filter(|p| p.to_lowercase() == palabra.to_lowercase())
        .count()
}

*/
