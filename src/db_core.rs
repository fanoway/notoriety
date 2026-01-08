use chrono::{DateTime, Local};
use rusqlite::{Connection, Result};
use std::fmt;

/// Representation of a single note
pub struct Note {
    /// ID for primary Key
    id: i32,
    /// Contents of the note
    content: String,
    /// Unix timestamp
    timestamp: i64,
}

impl fmt::Debug for Note {
    /// Custom debug formatter to format the timestamp to RFC 2822
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Convert timestamp to RFC 2822 formatted string in local timezone
        // Errors return an empty string
        let date_str = match DateTime::from_timestamp(self.timestamp, 0) {
            Some(t) => t.with_timezone(&Local).to_rfc2822(),
            None => String::new(),
        };

        f.debug_struct("Note")
            .field("id", &self.id)
            .field("date", &date_str)
            .field("content", &self.content)
            .finish()
    }
}

impl Note {
    /// Creates a note with an automatic timestamp
    ///
    /// ID is set to 0 as it is handled by DB when writing
    /// ```
    /// use db_core::Note;
    /// let note = Note::new("Important thing to make a note of");
    /// ```
    pub fn new(content: &str) -> Note {
        Note {
            id: 0,
            content: content.to_string(),
            timestamp: Local::now().timestamp(),
        }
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
            timestamp  INTEGER NOT NULL
        )",
        (), // empty list of parameters.
    )
}

pub fn add_note(conn: &Connection, note: Note) -> Result<usize> {
    conn.execute(
        "INSERT INTO notes (content, timestamp) VALUES (?1, ?2)",
        (&note.content, &note.timestamp), // empty list of parameters.
    )
}

pub fn get_notes(conn: &Connection) -> Result<()> {
    let mut stmt = conn.prepare("SELECT id, content, timestamp FROM notes")?;
    let note_iter = stmt.query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            content: row.get(1)?,
            timestamp: row.get(2)?,
        })
    })?;

    for note in note_iter {
        println!("Found note {:?}", note?);
    }
    Ok(())
}
