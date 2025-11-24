# Proyecto: Calculadora CLI

## Descripción

Crea una calculadora interactiva de línea de comandos que permita realizar operaciones matemáticas básicas.

## Requisitos

Implementa las siguientes funcionalidades:

1. Menú interactivo que muestre las operaciones disponibles
2. Lectura de entrada del usuario para:
   - Selección de operación
   - Ingreso de números
3. Operaciones básicas:
   - Suma
   - Resta
   - Multiplicación
   - División (con manejo de división por cero)
4. Validación de entrada
5. Opción para salir del programa

## Cómo ejecutar

```bash
cargo run
```

## Ejemplo de uso

```
=== Calculadora CLI ===
Operaciones disponibles: suma, resta, multiplicacion, division, salir

Selecciona una operación:
suma
Ingresa el primer número:
10
Ingresa el segundo número:
5
Resultado: 15

Selecciona una operación:
salir
Hasta luego!
```

## Desafíos adicionales

Una vez completes el proyecto básico, intenta agregar:

1. Más operaciones matemáticas (potencia, raíz cuadrada, módulo)
2. Historial de operaciones
3. Modo por lotes (leer múltiples operaciones de un archivo)
4. Calculadora científica con funciones trigonométricas

## Conceptos practicados

- Variables y mutabilidad
- Tipos de datos
- Funciones
- Control de flujo (if, loop, match)
- Entrada/salida con `std::io`
- Manejo de errores con `Result` y `match`
