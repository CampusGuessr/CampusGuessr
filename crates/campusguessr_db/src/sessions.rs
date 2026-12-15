use rusqlite::{Connection, Result, params};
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

pub fn create(conn: &Connection, id: &str, file_id: i64) -> Result<Session> {
    conn.execute(
        "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES (?, ?, 0, 0)",
        params![id, file_id],
    )?;
    Ok(Session {
        id: id.to_string(),
        file_id,
        answered: false,
    })
}

pub fn load(conn: &Connection, id: &str) -> Result<Option<Session>> {
    let mut stmt = conn.prepare("SELECT id, file_id, answered FROM sessions WHERE id = ?")?;
    let mut rows = stmt.query(params![id])?;
    let row = rows.next()?;
    if let Some(row) = row {
        Ok(Some(Session {
            id: row.get(0)?,
            file_id: row.get(1)?,
            answered: row.get(2)?,
        }))
    } else {
        Ok(None)
    }
}

pub fn mark_answered(conn: &Connection, id: &str) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE sessions SET answered = 1 WHERE id = ? AND answered = 0",
        params![id],
    )?;
    Ok(changed > 0)
}

pub fn set_round(conn: &Connection, id: &str, file_id: i64) -> Result<bool> {
    let changed = conn.execute(
        "UPDATE sessions SET file_id = ?, answered = 0 WHERE id = ? AND answered = 1",
        params![file_id, id],
    )?;
    Ok(changed > 0)
}

//später zum Aufräumen der Datenbank, wenn Sessions zu alt sind
pub fn delete_expired(_conn: &Connection, _expiration_time: i64) -> Result<usize> {
    todo!()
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

    #[test]
    fn schema_rejects_invalid_answered_value() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result = conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('false', 1, 2, 3)",
            [],
        );
        assert!(
            is_constraint_violation(&result),
            "Erwartet ConstraintViolation, erhalten {:?}",
            result
        );
    }

    #[test]
    fn load_returns_none_for_unknown_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let result = load(&conn, "unknown_id").unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn load_returns_existing_session() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        conn.execute(
            "INSERT INTO sessions (id, file_id, answered, last_seen) VALUES ('existing_session', 1, 1, 3)",
            [],
        ).unwrap();
        let result = load(&conn, "existing_session").unwrap();
        assert_eq!(
            result,
            Some(Session {
                id: "existing_session".to_string(),
                file_id: 1,
                answered: true
            })
        );
    }
    #[test]
    fn create_returns_and_stores_session() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let session = create(&conn, "new_session", 42).unwrap();
        assert_eq!(
            session,
            Session {
                id: "new_session".to_string(),
                file_id: 42,
                answered: false
            }
        );
        let loaded_session = load(&conn, "new_session").unwrap().unwrap();
        assert_eq!(loaded_session, session);
    }

    #[test]
    fn create_fails_for_duplicate_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "duplicate_session", 1).unwrap();
        let result = create(&conn, "duplicate_session", 2);
        assert!(
            is_constraint_violation(&result),
            "Erwartet ConstraintViolation, erhalten {:?}",
            result
        );
    }
    #[test]
    fn mark_answered_sets_answered_flag() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "session_to_mark", 1).unwrap();
        let changed = mark_answered(&conn, "session_to_mark").unwrap();
        assert!(changed, "Erwartet true, erhalten false");
        let loaded_session = load(&conn, "session_to_mark").unwrap().unwrap();
        assert!(
            loaded_session.answered,
            "Erwartet answered = true, erhalten {:?}",
            loaded_session
        );
    }
    #[test]
    fn mark_answered_returns_false_for_unknown_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let changed = mark_answered(&conn, "unknown_session").unwrap();
        assert!(!changed, "Erwartet false, erhalten true");
    }
    #[test]
    fn mark_answered_twice_returns_false_second_time() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "session_to_mark_twice", 1).unwrap();
        let changed_first = mark_answered(&conn, "session_to_mark_twice").unwrap();
        assert!(
            changed_first,
            "Erwartet true beim ersten Aufruf, erhalten false"
        );
        let changed_second = mark_answered(&conn, "session_to_mark_twice").unwrap();
        assert!(
            !changed_second,
            "Erwartet false beim zweiten Aufruf, erhalten true"
        );
    }
    #[test]
    fn set_round_changes_file_and_resets_answered() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "session_to_set_round", 1).unwrap();
        let _ = mark_answered(&conn, "session_to_set_round").unwrap();
        assert!(
            set_round(&conn, "session_to_set_round", 2).unwrap(),
            "Erwartet true beim Setzen der Runde, erhalten false"
        );
        let loaded_session = load(&conn, "session_to_set_round").unwrap().unwrap();
        assert_eq!(
            loaded_session,
            Session {
                id: "session_to_set_round".to_string(),
                file_id: 2,
                answered: false
            },
            "Erwartet Session mit file_id = 2 und answered = false, erhalten {:?}",
            loaded_session
        );
    }
    #[test]
    fn set_round_returns_false_for_unknown_id() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let changed = set_round(&conn, "unknown_session", 2).unwrap();
        assert!(!changed, "Erwartet false, erhalten true");
    }

    #[test]
    fn set_round_requires_answered_session() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "session_to_set_round", 1).unwrap();
        let changed = set_round(&conn, "session_to_set_round", 2).unwrap();
        assert!(!changed, "Erwartet false, erhalten true");
        let loaded_session = load(&conn, "session_to_set_round").unwrap().unwrap();
        assert_eq!(
            loaded_session,
            Session {
                id: "session_to_set_round".to_string(),
                file_id: 1,
                answered: false,
            },
            "Die Session darf sich nicht verändert haben"
        );
    }

    #[test]
    fn set_round_only_changes_given_session() {
        let conn = Connection::open_in_memory().unwrap();
        create_table(&conn).unwrap();
        let _ = create(&conn, "session_a", 1).unwrap();
        let _ = create(&conn, "session_b", 5).unwrap();
        assert!(mark_answered(&conn, "session_a").unwrap());
        assert!(mark_answered(&conn, "session_b").unwrap());

        let changed = set_round(&conn, "session_a", 2).unwrap();
        assert!(changed, "Erwartet true, erhalten false");

        let session_a = load(&conn, "session_a").unwrap().unwrap();
        let session_b = load(&conn, "session_b").unwrap().unwrap();
        assert_eq!(
            session_a,
            Session {
                id: "session_a".to_string(),
                file_id: 2,
                answered: false,
            }
        );
        assert_eq!(
            session_b,
            Session {
                id: "session_b".to_string(),
                file_id: 5,
                answered: true,
            },
            "Session b darf sich nicht verändert haben"
        );
    }
}
