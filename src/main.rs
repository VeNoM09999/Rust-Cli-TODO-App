#![allow(warnings)]
use std::io::{Write, stdin, stdout};

use crate::utils::todo::{CliApp, NoteApp};

mod utils;

enum Commands {
    Add {
        title: String,
        description: String,
    },
    List,
    Show {
        id: u32,
    },
    Update {
        id: u32,
        title: String,
        description: String,
    },
    Delete {
        id: u32,
    },
    Error(String),
    Help,
    Exit,
    Any,
}

fn main() -> std::io::Result<()> {
    let mut app = CliApp::new();
    app.load_from_file("todos.json");

    println!("Welcome to TODO-CLI");
    println!("Type 'help' to see avaiable commands.");

    let stdin = std::io::stdin();

    loop {
        app.save_to_file();
        print!("> ");

        std::io::stdout().flush()?;

        let mut line = String::new();

        if stdin.read_line(&mut line)? == 0 {
            break;
        }

        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let command = parse_line(line);

        match command {
            Some(Commands::Add { title, description }) => {
                clear_screen();
                app.Create(&title, &description);
                app.save_to_file();
                println!("*Saved todo with title {}", title);
            }
            Some(Commands::List) => {
                clear_screen();
                println!("*Listing todos...");

                app.todo_list
                    .iter()
                    .enumerate()
                    .for_each(|(index, todo)| print!("*{}: - {}\n", index + 1, todo.title)); //Adding 1 to not show whole numbers
            }
            Some(Commands::Show { id }) => {
                clear_screen();
                let todo = app.Read(id);
                if let Some(t) = todo {
                    println!("-----Viewing Todo #{}-----", id + 1); //Adding 1 to not show whole numbers
                    print!("\nTitle - {}\nDescription \n {}\n", t.title, t.description);
                }
            }
            Some(Commands::Update {
                id,
                title,
                description,
            }) => {
                clear_screen();
                let _ = app.Update(id, &title, &description);
                println!("Updated todo with id {}", id + 1); //Adding 1 to not show whole numbers
            }

            Some(Commands::Delete { id }) => {
                clear_screen();
                let _ = app.Delete(id);
                println!("Deleted todo with id: {}", id + 1); //Adding 1 to not show whole numbers
            }
            Some(Commands::Exit) => {
                clear_screen();
                app.save_to_file();
                return Ok(());
            }
            Some(Commands::Help) => {
                clear_screen();

                print!(
                    r#"(*_____CLI Usage_____*)
**Commands**
-- list -> To view all todos list
-- show -> To view a full todo
-- add -> To create a new todo
-- update -> To update a existing todo
-- delete -> To delete a existing todo
"#
                )
            }

            _ => {
                clear_screen();

                println!("** Use 'help' command to view all avaialbe commands")
            }
        }
    }

    Ok(())
}

fn parse_line(line: &str) -> Option<Commands> {
    match line {
        "add" => {
            // Clearing Terminal
            std::io::stdout().flush();
            println!("----- Creating New Todo ----- \n");

            println!("** Todo Title");

            // Taking Title as input
            let mut title = String::new();
            stdin().read_line(&mut title);
            clear_screen();
            println!("----- Creating New Todo ----- \n");

            println!("** Todo Description");
            // Taking Description as input
            let mut description = String::new();
            stdin().read_line(&mut description);

            Some(Commands::Add {
                title: title,
                description: description,
            })
        }
        "list" => Some(Commands::List),
        "show" => {
            stdout().flush();

            println!("** Todo id");

            let mut id = String::new();
            stdin().read_line(&mut id);

            let id = id.trim(); // trim whitespace and newline
            let num_id = match id.parse::<u32>() {
                Ok(v) => {
                    if v > 1 {
                        v - 1 //Removing 1 to target correct todo
                    } else {
                        0
                    }
                }
                Err(e) => {
                    eprintln!("Coulnt parse '{}' as a number: {}", id, e);
                    return None;
                }
            };

            Some(Commands::Show { id: num_id })
        }
        "update" => {
            stdout().flush();

            println!("** Todo id");
            let mut id = String::new();
            stdin().read_line(&mut id);
            let id = id.trim();
            let num_id = match id.parse::<u32>() {
                Ok(v) => {
                    if v > 0 {
                        v - 1 //Removing 1 to target correct todo
                    } else {
                        0
                    }
                }
                Err(e) => {
                    eprintln!("Coulnt parse '{}' as a number: {}", id, e);
                    return None;
                }
            };
            clear_screen();
            println!("-----Editing Todo Title #'{}'----- \n", id);

            println!("** New Title");

            let mut title = String::new();
            stdin().read_line(&mut title);
            clear_screen();

            println!("-----Editing Todo Description #'{}'----- \n", id);

            println!("** New Description");

            let mut description = String::new();
            stdin().read_line(&mut description);

            Some(Commands::Update {
                id: num_id,
                title: title,
                description: description,
            })
        }
        "delete" => {
            stdout().flush();

            println!("** Todo id?");
            let mut id = String::new();
            stdin().read_line(&mut id);

            let id = id.trim();
            let num_id = match id.parse::<u32>() {
                Ok(v) => {
                    if v > 0 {
                        v - 1 //Removing 1 to target correct todo
                    } else {
                        0
                    }
                }
                Err(e) => {
                    eprintln!("Coulnt parse '{}' as a number: {}", id, e);
                    return None;
                }
            };
            Some(Commands::Delete { id: num_id })
        }
        "exit" => {
            stdout().flush();
            Some(Commands::Exit)
        }
        "help" => {
            stdout().flush();
            Some(Commands::Help)
        }
        _ => {
            stdout().flush();
            Some(Commands::Any)
        }
    }
}

fn clear_screen() {
    // ANSI escape code to clear screen and move cursor to top-left
    print!("\x1B[2J\x1B[1;1H");
    std::io::stdout().flush().unwrap();
}
