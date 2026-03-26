use rusqlite::{Connection, Result};
use chrono::Local;

#[derive(Debug, Clone)]
pub struct Task {
    pub id: i32,
    pub description: String,
    pub completed: bool,
    pub created_at: String,
}

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn new() -> Result<Self> {
        let conn = Connection::open("todos.db")?;
        conn.execute(
            "CREATE TABLE IF NOT EXISTS todos (
                id INTEGER PRIMARY KEY,
                description TEXT NOT NULL,
                completed BOOLEAN NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL
            )",
            (),
        )?;
        Ok(Self { conn })
    }

    pub fn get_all_tasks(&self) -> Result<Vec<Task>> {
        let mut stmt = self.conn.prepare("SELECT id, description, completed, created_at FROM todos ORDER BY id ASC")?;
        let task_iter = stmt.query_map([], |row| {
            Ok(Task {
                id: row.get(0)?,
                description: row.get(1)?,
                completed: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;

        let mut tasks = Vec::new();
        for task in task_iter {
            tasks.push(task?);
        }
        Ok(tasks)
    }

    pub fn add_task(&self, description: &str) -> Result<()> {
        let now = Local::now().to_rfc3339();
        self.conn.execute(
            "INSERT INTO todos (description, created_at) VALUES (?1, ?2)",
            (&description, &now),
        )?;
        Ok(())
    }

    pub fn toggle_task(&self, id: i32, current_status: bool) -> Result<()> {
        let new_status = !current_status;
        self.conn.execute(
            "UPDATE todos SET completed = ?1 WHERE id = ?2",
            (new_status, id),
        )?;
        Ok(())
    }

    pub fn delete_task(&self, id: i32) -> Result<()> {
        self.conn.execute("DELETE FROM todos WHERE id = ?1", [id])?;
        Ok(())
    }
}
