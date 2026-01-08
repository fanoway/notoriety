#![crate_name = "notoriety"]

use db_core::Note;
use std::io;

pub mod db_core;

fn main() {
    let conn = db_core::get_connection().expect("Connection not made");

    db_core::create_note_table(&conn).expect("Table not made");

    for _ in 0..2 {
        println!("Write Note:");

        let mut note_content = String::new();

        io::stdin()
            .read_line(&mut note_content)
            .expect("Failed to read line");
        // Trim new line characters at end of note content
        let trim_chars: &[_] = &['\n', '\r'];
        let note = Note::new(note_content.trim_end_matches(trim_chars));
        db_core::add_note(&conn, note).expect("Note not written to db");
    }

    db_core::get_notes(&conn).expect("Error getting notes")
}
