use chrono::{DateTime, Local};
use rusqlite::{Connection, Result};
use std::fmt;

struct Note {
    id: i32,
    content: String,
    date: i64,
}

impl fmt::Debug for Note {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Note")
            .field("id", &self.id)
            .field(
                "date",
                &DateTime::from_timestamp(self.date, 0)
                    .expect("date err")
                    .with_timezone(&Local)
                    .to_rfc2822(),
            )
            .field("content", &self.content)
            .finish()
    }
}

pub fn get_connection() -> Result<Connection> {
    Connection::open_in_memory()
}

pub fn create_note_table(conn: &Connection) -> Result<usize> {
    conn.execute(
        "CREATE TABLE notes (
            id    INTEGER PRIMARY KEY,
            content  TEXT NOT NULL,
            date  INTEGER NOT NULL
        )",
        (), // empty list of parameters.
    )
}

pub fn add_note(conn: &Connection, content: String) -> Result<usize> {
    let note = Note {
        id: 0,
        content,
        date: Local::now().timestamp(),
    };

    conn.execute(
        "INSERT INTO notes (content, date) VALUES (?1, ?2)",
        (&note.content, &note.date), // empty list of parameters.
    )
}

pub fn get_notes(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("SELECT id, content, date FROM notes")?;
    let note_iter = stmt.query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            content: row.get(1)?,
            date: row.get(2)?,
        })
    })?;

    for note in note_iter {
        println!("Found note {:?}", note?);
    }
    Ok(())
}
