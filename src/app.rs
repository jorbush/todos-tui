use crate::db::{Db, Task};

pub enum InputMode {
    Normal,
    Editing,
}

pub struct App {
    pub db: Db,
    pub tasks: Vec<Task>,
    pub selected_index: usize,
    pub input: String,
    pub input_mode: InputMode,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> rusqlite::Result<Self> {
        let db = Db::new()?;
        let tasks = db.get_all_tasks()?;
        Ok(Self {
            db,
            tasks,
            selected_index: 0,
            input: String::new(),
            input_mode: InputMode::Normal,
            should_quit: false,
        })
    }

    pub fn reload_tasks(&mut self) -> rusqlite::Result<()> {
        self.tasks = self.db.get_all_tasks()?;
        if self.selected_index >= self.tasks.len() && !self.tasks.is_empty() {
            self.selected_index = self.tasks.len() - 1;
        } else if self.tasks.is_empty() {
            self.selected_index = 0;
        }
        Ok(())
    }

    pub fn next(&mut self) {
        if !self.tasks.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.tasks.len();
        }
    }

    pub fn previous(&mut self) {
        if !self.tasks.is_empty() {
            if self.selected_index > 0 {
                self.selected_index -= 1;
            } else {
                self.selected_index = self.tasks.len() - 1;
            }
        }
    }

    pub fn toggle_selected(&mut self) -> rusqlite::Result<()> {
        if let Some(task) = self.tasks.get(self.selected_index) {
            self.db.toggle_task(task.id, task.completed)?;
            self.reload_tasks()?;
        }
        Ok(())
    }

    pub fn delete_selected(&mut self) -> rusqlite::Result<()> {
        if let Some(task) = self.tasks.get(self.selected_index) {
            self.db.delete_task(task.id)?;
            self.reload_tasks()?;
        }
        Ok(())
    }

    pub fn add_task_from_input(&mut self) -> rusqlite::Result<()> {
        let trimmed = self.input.trim();
        if !trimmed.is_empty() {
            self.db.add_task(trimmed)?;
            self.input.clear();
            self.reload_tasks()?;
        }
        Ok(())
    }
}
