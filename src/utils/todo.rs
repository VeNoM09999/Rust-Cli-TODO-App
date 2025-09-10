use std::fs;
use std::io::Result;

use serde::{Deserialize, Serialize};
use serde_json::to_string_pretty;

#[derive(Serialize, Deserialize)]
pub struct Todo {
    pub title: String,
    pub description: String,
}

pub enum CLIError {
    NotFound(u32),
    Validation(String),
}

pub struct CliApp {
    pub todo_list: Vec<Todo>,
}

pub trait NoteApp {
    fn Create(&mut self, title: &str, description: &str) -> usize;
    fn Read(&self, id: u32) -> Option<&Todo>;
    fn Update(
        &mut self,
        id: u32,
        new_title: &str,
        new_description: &str,
    ) -> core::result::Result<(), CLIError>;
    fn Delete(&mut self, id: u32) -> core::result::Result<(), CLIError>;
}

impl NoteApp for CliApp {
    fn Create(&mut self, title: &str, description: &str) -> usize {
        let todo = Todo {
            title: title.to_string(),
            description: description.to_string(),
        };
        self.todo_list.push(todo);
        self.todo_list.len() - 1
    }

    fn Read(&self, id: u32) -> Option<&Todo> {
        self.todo_list.get(id as usize)
    }

    fn Update(
        &mut self,
        id: u32,
        new_title: &str,
        new_description: &str,
    ) -> core::result::Result<(), CLIError> {
        match self.todo_list.get_mut(id as usize) {
            Some(todo) => {
                todo.title = new_title.to_string();
                todo.description = new_description.to_string();
                Ok(())
            }
            None => Err(CLIError::NotFound(id as u32)),
        }
    }

    fn Delete(&mut self, id: u32) -> core::result::Result<(), CLIError> {
        if self.todo_list.len() > id as usize {
            self.todo_list.remove(id as usize);
            Ok(())
        } else {
            Err(CLIError::NotFound(id as u32))
        }
    }
}

impl CliApp {
    pub fn new() -> Self {
        Self {
            todo_list: Vec::new(),
        }
    }

    pub fn save_to_file(&self) -> &Self {
        let json = to_string_pretty(&self.todo_list);
        if let Ok(res) = json {
            let _ = fs::write("todos.json", res);
        }
        self
    }

    pub fn load_from_file(&mut self, path: &str) -> &Self {
        let data = fs::read_to_string(path);
        if let Ok(d) = data {
            match serde_json::from_str::<Vec<Todo>>(&d) {
                Ok(val) => {
                    self.todo_list = val;
                }
                Err(_e) => {
                    eprintln!("No Previous saved todos found")
                }
            }
        }
        self
    }
}
