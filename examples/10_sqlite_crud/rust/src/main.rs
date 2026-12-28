use rusqlite::{Connection, Result, params};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

pub fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE notes (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            title TEXT NOT NULL,
            done INTEGER NOT NULL DEFAULT 0
        );",
    )
}

pub fn create_note(conn: &Connection, title: &str) -> Result<Note> {
    conn.query_row(
        "INSERT INTO notes(title, done) VALUES(?1, 0) RETURNING id, title, done",
        params![title],
        |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                done: row.get::<_, i64>(2)? != 0,
            })
        },
    )
}

pub fn list_notes(conn: &Connection) -> Result<Vec<Note>> {
    let mut stmt = conn.prepare("SELECT id, title, done FROM notes ORDER BY id")?;
    let rows = stmt.query_map([], |row| {
        Ok(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            done: row.get::<_, i64>(2)? != 0,
        })
    })?;
    rows.collect()
}

pub fn mark_done(conn: &Connection, id: i64) -> Result<usize> {
    conn.execute("UPDATE notes SET done = 1 WHERE id = ?1", params![id])
}

pub fn delete_note(conn: &Connection, id: i64) -> Result<usize> {
    conn.execute("DELETE FROM notes WHERE id = ?1", params![id])
}

fn main() -> Result<()> {
    let conn = Connection::open_in_memory()?;
    init_schema(&conn)?;
    let n = create_note(&conn, "Compare rusqlite and bsqlite")?;
    println!("created note #{}: {}", n.id, n.title);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crud_lifecycle() -> Result<()> {
        let conn = Connection::open_in_memory()?;
        init_schema(&conn)?;

        let n1 = create_note(&conn, "Write Rust example")?;
        let n2 = create_note(&conn, "Write Blood example")?;
        assert_eq!(n1.id, 1);
        assert_eq!(n2.id, 2);

        mark_done(&conn, n1.id)?;
        let notes = list_notes(&conn)?;
        assert_eq!(notes.len(), 2);
        assert!(notes[0].done);
        assert!(!notes[1].done);

        delete_note(&conn, n2.id)?;
        let remaining = list_notes(&conn)?;
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].title, "Write Rust example");
        Ok(())
    }

    #[test]
    fn test_transaction_rollback() -> Result<()> {
        let mut conn = Connection::open_in_memory()?;
        init_schema(&conn)?;
        create_note(&conn, "persisted")?;

        {
            let tx = conn.transaction()?;
            create_note(&tx, "rolled back")?;
            tx.rollback()?;
        }

        let notes = list_notes(&conn)?;
        assert_eq!(notes.len(), 1);
        assert_eq!(notes[0].title, "persisted");
        Ok(())
    }
}
