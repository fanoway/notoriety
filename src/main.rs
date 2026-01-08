use std::io;

mod db_core;

fn main() {
    let conn = db_core::get_connection().expect("Connection not made");

    db_core::create_note_table(&conn).expect("Table not made");

    for _ in 1..2 {
        println!("Write Note:");

        let mut note_content = String::new();

        io::stdin()
            .read_line(&mut note_content)
            .expect("Failed to read line");

        db_core::add_note(&conn, note_content).expect("Note not written to db");
    }

    db_core::get_notes(&conn).expect("Error getting notes")
}
