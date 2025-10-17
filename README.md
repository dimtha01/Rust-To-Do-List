# Rust To-Do List

[![Rust](https://img.shields.io/badge/rust-1.70.0-orange.svg)](https://www.rust-lang.org/)
[![SQLite](https://img.shields.io/badge/sqlite-%2307405e.svg?style=for-the-badge&logo=sqlite&logoColor=white)](https://www.sqlite.org/)
[![Crates.io](https://img.shields.io/badge/crates.io-console-orange.svg)](https://crates.io/crates/console)
[![Crates.io](https://img.shields.io/badge/crates.io-dialoguer-orange.svg)](https://crates.io/crates/dialoguer)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

Un gestor de tareas de línea de comandos simple y eficiente desarrollado en Rust.

## Tabla de Contenidos

- [Resumen](#resumen)
- [Características Principales](#características-principales)
- [Base de Datos](#base-de-datos)
- [Pila Tecnológica](#pila-tecnológica)
- [Requisitos Previos](#requisitos-previos)
- [Instalación](#instalación)
- [Uso](#uso)
- [Estructura del Proyecto](#estructura-del-proyecto)
- [Pruebas](#pruebas)
- [Licencia](#licencia)
- [Pie del Documento](#pie-del-documento)

## Resumen

**Rust To-Do List** es una aplicación de consola para gestionar una lista de tareas pendientes. Permite a los usuarios agregar, listar, marcar como completadas, y eliminar tareas directamente desde la terminal. La aplicación utiliza una base de datos **SQLite** para persistir los datos, que se almacena en el directorio home del usuario.

Los objetivos clave del proyecto son:
- **Eficiencia:** Ser una herramienta rápida y con bajo consumo de recursos.
- **Simplicidad:** Ofrecer una interfaz de comandos clara y fácil de usar.
- **Aprendizaje:** Servir como un proyecto práctico para aprender y aplicar conceptos de Rust.

## Características Principales

- **Agregar tareas:** Añade nuevas tareas a tu lista.
- **Listar tareas:** Muestra todas las tareas pendientes y completadas.
- **Marcar tareas:** Cambia el estado de una tarea entre "Pendiente" y "Completada".
- **Eliminar tareas:** Borra tareas de la lista de forma permanente.
- **Reiniciar lista:** Elimina todas las tareas existentes.
- **Ordenar tareas:** Muestra las tareas ordenadas por su estado.
- **Persistencia:** Las tareas se guardan en una base de datos SQLite.

## Base de Datos

Este proyecto utiliza **SQLite** como motor de base de datos para garantizar la portabilidad y la facilidad de uso. La base de datos se crea automáticamente en un archivo llamado `todo.sqlite` dentro de la carpeta `todo_db/` en el directorio *home* del usuario.

- **Motor:** SQLite
- **Librería Rust:** `rusqlite`
- **Ubicación:** `~/todo_db/todo.sqlite`

## Pila Tecnológica

| Categoría      | Tecnología | Versión  | Uso Principal                               |
|----------------|------------|----------|---------------------------------------------|
| Lenguaje       | Rust       | 2021     | Lógica principal de la aplicación           |
| Base de Datos  | Rusqlite   | 0.29.0   | Interacción con la base de datos SQLite     |
| CLI UI         | console    | 0.15.7   | Estilizado de la salida en la consola       |
| CLI Prompts    | dialoguer  | 0.11.0   | Creación de menús interactivos en la consola|

## Requisitos Previos

- [Rust](https://www.rust-lang.org/tools/install) (última versión estable recomendada)
- [Git](https://git-scm.com/)

## Instalación

1.  **Clona el repositorio:**
    ```bash
    git clone https://github.com/tu-usuario/rust-todo-list-main.git
    cd rust-todo-list-main
    ```

2.  **Ejecuta el proyecto:**
    Puedes ejecutar los comandos directamente con Cargo.
    ```bash
    cargo run -- --help
    ```

3.  **(Opcional) Compila e instala el binario:**
    Si prefieres usar un ejecutable independiente, primero compílalo.
    ```bash
    cargo build --release
    ```
    Luego, puedes ejecutar el binario directamente (`target/release/todo`) o instalarlo en tu sistema para un acceso global.

## Uso

Existen dos maneras de ejecutar la aplicación: en modo de desarrollo con Cargo o usando el binario compilado para producción.

### Modo de Desarrollo

Utiliza `cargo run --` para ejecutar los comandos. El separador `--` es necesario para que los argumentos se pasen a tu programa en lugar de a Cargo.

| Comando                  | Alias | Descripción                                       | Ejemplo                                                 |
|--------------------------|-------|---------------------------------------------------|---------------------------------------------------------|
| `agregar [TAREA]`        | `add` | Añade una nueva tarea a la lista.                 | `cargo run -- agregar "Comprar leche"`                  |
| `listar`                 | `list`| Muestra todas las tareas.                         | `cargo run -- listar`                                   |
| `alternar [ID]`          | `toggle`| Cambia el estado de una tarea (pendiente/completada). | `cargo run -- alternar 3`                               |
| `eliminar [ID]`          | `rm`  | Elimina una tarea por su ID.                      | `cargo run -- eliminar 5`                               |
| `ordenar`                | `sort`| Ordena las tareas por estado.                     | `cargo run -- ordenar`                                  |
| `reiniciar`              | `reset`| Borra todas las tareas (pide confirmación).       | `cargo run -- reiniciar`                                |
| `ayuda`                  | `help`| Muestra el menú de ayuda.                         | `cargo run -- ayuda`                                    |

### Modo de Producción (Build)

Después de compilar el proyecto con `cargo build --release`, puedes usar el ejecutable directamente. El binario se encuentra en `target/release/`.

| Comando                  | Alias | Descripción                                       | Ejemplo (Linux/macOS)                                   | Ejemplo (Windows)                                     |
|--------------------------|-------|---------------------------------------------------|---------------------------------------------------------|-------------------------------------------------------|
| `agregar [TAREA]`        | `add` | Añade una nueva tarea a la lista.                 | `./target/release/todo agregar "Comprar leche"`         | `target\release\todo.exe agregar "Comprar leche"`     |
| `listar`                 | `list`| Muestra todas las tareas.                         | `./target/release/todo listar`                          | `target\release\todo.exe listar`                      |
| `alternar [ID]`          | `toggle`| Cambia el estado de una tarea (pendiente/completada). | `./target/release/todo alternar 3`                      | `target\release\todo.exe alternar 3`                  |
| `eliminar [ID]`          | `rm`  | Elimina una tarea por su ID.                      | `./target/release/todo eliminar 5`                      | `target\release\todo.exe eliminar 5`                  |
| `ordenar`                | `sort`| Ordena las tareas por estado.                     | `./target/release/todo ordenar`                         | `target\release\todo.exe ordenar`                     |
| `reiniciar`              | `reset`| Borra todas las tareas (pide confirmación).       | `./target/release/todo reiniciar`                       | `target\release\todo.exe reiniciar`                   |
| `ayuda`                  | `help`| Muestra el menú de ayuda.                         | `./target/release/todo ayuda`                           | `target\release\todo.exe ayuda`                       |


## Estructura del Proyecto

```
rust-todo-list-main/
├── src/
│   ├── main.rs      # Punto de entrada, maneja los argumentos de la CLI
│   └── lib.rs       # Lógica principal, struct Todo, interacción con DB
├── Cargo.toml       # Manifiesto del proyecto y dependencias
├── build.sh         # Script de ejemplo para construir el proyecto
└── README.md        # Este archivo
```

## Pruebas

El proyecto incluye un conjunto de pruebas unitarias para asegurar que la lógica principal funciona como se espera. Para ejecutar las pruebas, usa el siguiente comando:

```bash
cargo test
```

## Licencia

Este proyecto está bajo la Licencia MIT. Consulta el archivo `LICENSE` para más detalles (Nota: el archivo `LICENSE` no ha sido creado aún).

## Pie del Documento

_Última actualización: 17 de Octubre de 2025