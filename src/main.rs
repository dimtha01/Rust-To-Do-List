extern crate todo;
use console::style;
use dialoguer::Confirm;
use rusqlite::Result;
use std::env;

use todo::*;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();

    // Obtiene una conexión a la base de datos
    let conn = get_connection()?;

    if args.len() == 1 {
        help()?;
        std::process::exit(0);
    }

    let command = &args[1];
    let suffix = &args[2..].iter().cloned().collect::<Vec<_>>().join(" ");

    match command.as_str() {
        "agregar" | "add" => {
            if suffix.as_str().is_empty() {
                help()?;
                std::process::exit(1);
            } else {
                Todo::add(&conn, suffix.as_str())?;
            }
            Ok(())
        }
        "listar" | "list" => {
            println!("Lista de TAREAS (ordenadas por ID):");
            let todos = Todo::list(&conn, false)?;
            Todo::print_list(todos)?;
            Ok(())
        }
        "alternar" | "toggle" => {
            if args.len() < 3 {
                help()?;
                std::process::exit(1);
            } else {
                let id = args[2].parse::<i32>().unwrap();
                Todo::toggle(&conn, id)?;
                println!("Tarea alternada con ID: {}", id);
            }
            Ok(())
        }
        "reiniciar" | "reset" => {
            let confirmation = Confirm::new()
                .with_prompt(
                    style("¿REALMENTE quieres reiniciar y borrar todas las tareas?")
                        .bright()
                        .red()
                        .to_string(),
                )
                .interact();

            match confirmation {
                Ok(c) => {
                    if c {
                        Todo::reset(&conn)?;
                        println!("Base de datos reiniciada. Todas las tareas han sido eliminadas.");
                    } else {
                        println!("¡Perfecto! No se reinició.");
                    }
                }
                Err(e) => {
                    eprintln!("{}", e)
                }
            }
            Ok(())
        }
        "eliminar" | "rm" => {
            if args.len() < 3 {
                help()?;
                std::process::exit(1);
            } else {
                let id = args[2].parse::<i32>().unwrap();
                Todo::rm(&conn, id)?;
                println!("Tarea eliminada con ID: {}", id);
            }
            Ok(())
        }
        "ordenar" | "sort" => {
            println!("Lista de TAREAS (ordenadas por estado):");
            let todos = Todo::list(&conn, true)?;
            Todo::print_list(todos)?;
            Ok(())
        }
        "ayuda" | "help" | "--help" | "-h" | _ => help(),
    }?;
    Ok(())
}
