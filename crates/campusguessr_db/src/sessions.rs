use rusqlite::{Connection, Result};
use std::path::Path;

#[derive(Debug, PartialEq, Clone)]
pub struct Session {
    pub id: String,
    pub file_id: i64,
    pub answered: bool,
}

fn create_table(conn: &Connection) -> Result<()> {
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sessions (
            id TEXT PRIMARY KEY NOT NULL CHECK (length(id) > 0),
            file_id INTEGER NOT NULL,
            answered BOOLEAN NOT NULL CHECK (answered IN (0, 1)),
            last_seen INTEGER NOT NULL
        )",
        [],
    )?;
    Ok(())
}

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    create_table(&conn)?;
    Ok(conn)
}

#[cfg(test)]
mod tests {

    use super::*;
    fn temp_db_path(test_name: &str) -> std::path::PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!("test_{}.db", test_name));
        path
    }
    fn is_constraint_violation<T>(result: &Result<T>) -> bool {
        matches!(result, Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == rusqlite::ErrorCode::ConstraintViolation)
    }
    #[test]
    fn create_table_can_run_twice() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        create_table(&conn).unwrap();
    }
    #[test]
    fn open_creates_table() {
        let path = temp_db_path("open_creates_the_table");
        if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
        {
            let conn = open(&path).unwrap();
            assert!(path.exists());
            let mut stmt = conn
                .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name='sessions'")
                .unwrap();
            let mut rows = stmt.query([]).unwrap();
            assert!(rows.next().unwrap().is_some());
        }
        std::fs::remove_file(&path).unwrap();
    }
    #[test]
    fn open_keeps_existing_rows() {
        let path = temp_db_path("open_keeps_existing_rows");
        if path.exists() {
            std::fs::remove_file(&path).unwrap();
        }
        {
            let conn = open(&path).unwrap();
            conn.execute(
                "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('test_session', 1, 1, 3)",
                [],
            ).unwrap();
        }
        {
            let conn = open(&path).unwrap();
            let count = conn
                .query_row("SELECT COUNT(*) FROM sessions", [], |row| {
                    row.get::<_, i64>(0)
                })
                .unwrap();
            assert_eq!(count, 1);
            drop(conn);
        }

        std::fs::remove_file(&path).unwrap();
    }
    #[test]
    fn schema_accepts_valid_row() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('valid_session', 1, 1, 3)",
            [],
        );
        assert!(result.is_ok(), "Erwartet Ok, erhalten {:?}", result);
    }
    #[test]
    fn schema_rejects_empty_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('', 1, 1, 3)",
            [],
        );
        assert!(
            is_constraint_violation(&result),
            "Erwartet ConstraintViolation, erhalten {:?}",
            result
        );
    }
    #[test]
    fn schema_rejects_null_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES (NULL, 1, 1, 3)",
            [],
        );
        assert!(
            is_constraint_violation(&result),
            "Erwartet ConstraintViolation, erhalten {:?}",
            result
        );
    }
    #[test]
    fn schema_rejects_duplicate_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result1 = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('duplicate_session', 1, 1, 3)",
            [],
        );
        assert!(result1.is_ok(), "Erwartet Ok, erhalten {:?}", result1);
        let result2 = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('duplicate_session', 2, 0, 4)",
            [],
        );
        assert!(
            is_constraint_violation(&result2),
            "Erwartet ConstraintViolation, erhalten {:?}",
            result2
        );
    }
}
