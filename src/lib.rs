use console::style;
use rusqlite::{Connection, Result};
use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

#[derive(Debug)]
pub struct Todo {
    pub id: i32,
    pub name: String,
    pub date_added: String, // Usando f64 para la marca de tiempo
    pub is_done: u8,
}

impl Todo {
    // Constructor para una nueva instancia de Todo
    pub fn new(id: i32, name: String, date_added: String, is_done: u8) -> Self {
        Todo {
            id,
            name,
            date_added,
            is_done,
        }
    }

    // Añade una nueva tarea a la base de datos
    pub fn add(conn: &Connection, name: &str) -> Result<()> {
        conn.execute("INSERT INTO todo (name) VALUES (?)", &[name])?;
        Ok(())
    }

    // Lista todas las entradas de tareas en la base de datos
    pub fn list(conn: &Connection, sort_by_status: bool) -> Result<Vec<Todo>> {
        let sql = if sort_by_status {
            "SELECT * FROM todo ORDER BY is_done, id"
        } else {
            "SELECT * FROM todo ORDER BY id"
        };
        let mut stmt = conn.prepare(sql)?;
        let todo_iter = stmt.query_map((), |row| {
            Ok(Todo::new(
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ))
        })?;

        let mut todos = Vec::new();
        for todo in todo_iter {
            todos.push(todo?);
        }
        Ok(todos)
    }

    // Alterna la propiedad 'is_done' de una Tarea
    pub fn toggle(conn: &Connection, id: i32) -> Result<()> {
        conn.execute("UPDATE todo SET is_done = 1 - is_done WHERE id = ?", &[&id])?;
        Ok(())
    }

    // Reinicia la base de datos, borrando todas las entradas
    pub fn reset(conn: &Connection) -> Result<()> {
        conn.execute("DELETE FROM todo", ())?;
        Ok(())
    }

    // Elimina una tarea
    pub fn rm(conn: &Connection, id: i32) -> Result<()> {
        conn.execute("DELETE FROM todo WHERE id = ?", &[&id])?;
        Ok(())
    }

    // Imprime una lista de objetos todo
    pub fn print_list(todos: Vec<Todo>) -> Result<()> {
        for todo in todos {
            // Estiliza la cadena que representa el estado
            let status = if todo.is_done == 1 {
                style("Completada").green()
            } else {
                style("Pendiente").red()
            };
            println!(
                "{:>4} | {:<44} {:<8} {}",
                style(todo.id).cyan().bright(),
                style(truncate_at(&todo.name, 44)).bright(),
                status,
                style(todo.date_added).dim(),
            );
        }
        Ok(())
    }
}

// Trunca un str y añade puntos suspensivos si es necesario
pub fn truncate_at(input: &str, max: i32) -> String {
    let max_len: usize = max as usize;
    if input.len() > max_len {
        let truncated = &input[..(max_len - 3)];
        return format!("{}...", truncated);
    };

    input.to_string()
}

// Devuelve una conexión, creando la base de datos si es necesario
pub fn get_connection() -> Result<Connection> {
    let db_folder = get_home() + "/" + "todo_db/";
    let db_file_path = db_folder.clone() + "todo.sqlite";
    verify_db_path(&db_folder)?;
    let conn = Connection::open(db_file_path)?;
    verify_db(&conn)?;
    Ok(conn)
}

// Función auxiliar que crea las tablas si no existen
pub fn verify_db(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS todo (
    	id	        INTEGER NOT NULL,
    	name	    TEXT NOT NULL,
    	date_added	REAL NOT NULL DEFAULT current_timestamp,
    	is_done	    NUMERIC NOT NULL DEFAULT 0,
    	    PRIMARY KEY(id AUTOINCREMENT)
    )",
        [], // sin parámetros para esta consulta
    )?;
    Ok(())
}

// Función auxiliar que crea la carpeta donde se debe almacenar la BD
// si no existe
pub fn verify_db_path(db_folder: &str) -> Result<()> {
    if !Path::new(db_folder).exists() {
        // Comprueba si la carpeta no existe
        match fs::create_dir(db_folder) {
            Ok(_) => println!("Carpeta '{}' creada.", db_folder),
            Err(e) => eprintln!("Error creando carpeta: {}", e),
        }
    }
    Ok(())
}

// Imprime la ayuda con una lista de comandos y parámetros
pub fn help() -> Result<()> {
    let help_title = "\nComandos disponibles:";
    let help_text = r###"    
        - agregar [TAREA] (o add)
            Añade nueva/s tarea/s
            Ejemplo: todo agregar "Construir un árbol"

        - listar (o list)
            Lista todas las tareas
            Ejemplo: todo listar

        - alternar [ID] (o toggle)
            Alterna el estado de una tarea (Completada/Pendiente)
            Ejemplo: todo alternar 2
        
        - eliminar [ID] (o rm)
            Elimina una tarea
            Ejemplo: todo eliminar 4
        
        - ordenar (o sort)
            Ordena las tareas completadas y pendientes
        
        - reiniciar (o reset)
            Elimina todas las tareas
        "###;

    println!("{}", style(help_title).cyan().bright());
    println!("{}", style(help_text).green());
    Ok(())
}

// Obtiene el directorio home del usuario para cada plataforma
fn get_home() -> String {
    let home_dir = match env::var("HOME") {
        Ok(path) => PathBuf::from(path),
        Err(_) => {
            // Fallback para Windows y macOS
            if cfg!(target_os = "windows") {
                if let Some(userprofile) = env::var("USERPROFILE").ok() {
                    PathBuf::from(userprofile)
                } else if let Some(homedrive) = env::var("HOMEDRIVE").ok() {
                    let homepath = env::var("HOMEPATH").unwrap_or("".to_string());
                    PathBuf::from(format!("{}{}", homedrive, homepath))
                } else {
                    panic!("Could not determine the user's home directory.");
                }
            } else if cfg!(target_os = "macos") {
                let home = env::var("HOME").unwrap_or("".to_string());
                PathBuf::from(home)
            } else {
                panic!("Could not determine the user's home directory.");
            }
        }
    };

    // Convierte el PathBuf a un &str
    match home_dir.to_str() {
        Some(home_str) => home_str.to_string(),
        None => panic!("Failed to convert home directory to a string."),
    }
}

/* ----------------------------------------------------------- 
 *    Pruebas
 * ---------------------------------------------------------*/

#[cfg(test)]
mod tests {
    use super::*;
    use lazy_static::lazy_static;
    use std::sync::Mutex;

    // Crea una conexión de base de datos persistente en memoria
    // crea las tablas si es necesario
    lazy_static! {
        static ref DATABASE_CONNECTION: Mutex<Connection> = {
            let conn = Connection::open_in_memory().expect("Failed to create in-memory database");
            verify_db(&conn).expect("Cannot create tables");
            Mutex::new(conn)
        };
    }

    fn reset_db(conn: &Connection) -> Result<()> {
        conn.execute("DELETE FROM todo", ())?;
        Ok(())
    }

    fn contains_task(todos: &Vec<Todo>, target_name: &str) -> bool {
        for todo in todos {
            if todo.name == target_name {
                return true;
            }
        }
        false
    }

    #[test]
    fn test_add_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        reset_db(&conn).expect("Messed up resetting the db");

        // Llama a la función add para añadir una tarea
        let name = "Test Todo";
        Todo::add(&conn, name).expect("Failed to add todo");

        // Consulta la base de datos para comprobar si la tarea fue añadida
        let mut stmt = conn
            .prepare("SELECT COUNT(*) FROM todo WHERE name = ?")
            .expect("Failed to prepare statement");
        let count: i32 = stmt
            .query_row(&[name], |row| row.get(0))
            .expect("Failed to query database");

        assert_eq!(count, 1, "Todo was not added to the database");
    }

    #[test]
    fn test_list_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        reset_db(&conn).expect("Messed up resetting the db");

        Todo::add(&conn, "Task 1").expect("Could not add todo");
        Todo::add(&conn, "Task 2").expect("Could not add todo");
        Todo::add(&conn, "Task 3").expect("Could not add todo");
        let todos = Todo::list(&conn, false).expect("Failed to list todo");

        assert_eq!(
            todos.len(),
            3,
            "Wrong number of todo items returned by list()"
        );
    }

    #[test]
    fn test_sort_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        reset_db(&conn).expect("Messed up resetting the db");

        Todo::add(&conn, "Task 1").expect("Could not add todo");
        Todo::add(&conn, "Task 2").expect("Could not add todo");
        Todo::add(&conn, "Task 3").expect("Could not add todo");
        let todos = Todo::list(&conn, false).expect("Failed to list todo");
        // alterna la primera entrada
        Todo::toggle(&conn, todos[0].id).expect("Could not toggle first todo");

        // true significa ordenado por estado
        let todos = Todo::list(&conn, true).expect("Failed to sort todos");

        assert_eq!(
            todos[2].name, "Task 1",
            "The todo marked as done was not the LAST one returned"
        );

        assert_eq!(
            todos.len(),
            3,
            "Wrong number of todo items returned by sort()"
        );
    }

    #[test]
    fn test_rm_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        reset_db(&conn).expect("Messed up resetting the db");

        Todo::add(&conn, "Task 1").expect("Could not add todo");
        Todo::add(&conn, "Task 2").expect("Could not add todo");
        Todo::add(&conn, "Task 3").expect("Could not add todo");
        let todos = Todo::list(&conn, false).expect("Failed to list todo");
        // alterna la primera entrada
        Todo::rm(&conn, todos[0].id).expect("Could not remove first todo");

        // true significa ordenado por estado
        let todos = Todo::list(&conn, false).expect("Failed to list todos");
        dbg!(&todos);

        assert_eq!(
            todos.len(),
            2,
            "Wrong number of todo items returned by sort()"
        );

        assert_eq!(
            contains_task(&todos, "Task 1"),
            false,
            "Task 1 was not deleted!"
        );
    }

    #[test]
    fn test_toggle_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        reset_db(&conn).expect("Messed up resetting the db");

        Todo::add(&conn, "Task 1").expect("Could not add todo");
        Todo::add(&conn, "Task 2").expect("Could not add todo");
        let todos = Todo::list(&conn, false).expect("Failed to list todo");
        // alterna la primera entrada
        Todo::toggle(&conn, todos[0].id).expect("Could not toggle first todo");

        // true significa ordenado por estado
        let todos = Todo::list(&conn, false).expect("Failed to sort todos");
        dbg!(&todos);

        assert_eq!(
            todos.len(),
            2,
            "Wrong number of todo items returned by toggle()"
        );

        // Verdadero y Falso se almacenan como 0 o 1 en la bd
        assert_eq!(todos[0].is_done, 1, "Task 1 was not toggled!");
    }

    #[test]
    fn test_reset_todo() {
        let conn = DATABASE_CONNECTION.lock().expect("Mutex lock failed");
        Todo::add(&conn, "Some task").expect("Could not add todo");
        Todo::reset(&conn).expect("Messed up resetting the db");

        let todos = Todo::list(&conn, false).expect("Failed to list todo");

        assert_eq!(todos.len(), 0, "There are still todos left after reset()");

        assert_eq!(
            contains_task(&todos, "Task 1"),
            false,
            "Task 1 was not deleted!"
        );
    }
}