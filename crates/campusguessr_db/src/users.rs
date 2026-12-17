use argon2::{
    Argon2,
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use rusqlite::{Connection, Result, params};
use serde::Serialize;
#[derive(Clone, PartialEq, Eq)]
pub struct StoredPasswordHash(pub String);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum UserRole {
    Player,
    Admin,
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Player => "player",
            UserRole::Admin => "admin",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "player" => Some(UserRole::Player),
            "admin" => Some(UserRole::Admin),
            _ => None,
        }
    }
}

impl StoredPasswordHash {
    pub fn hash(plain: &str) -> Result<Self, argon2::password_hash::Error> {
        let argon2 = Argon2::default();
        let hash = argon2.hash_password(plain.as_bytes())?.to_string();
        Ok(Self(hash))
    }

    pub fn verify(&self, plain: &str) -> bool {
        let Ok(parsed_hash) = PasswordHash::new(&self.0) else {
            return false;
        };
        Argon2::default()
            .verify_password(plain.as_bytes(), &parsed_hash)
            .is_ok() //Result to true/false
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password_hash: StoredPasswordHash,
    pub role: UserRole,
}

pub fn create_user_table(conn: &Connection) -> Result<()> {
    conn.execute (
        "CREATE TABLE IF NOT EXISTS users (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        username TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(username)) BETWEEN 3 AND 20),
        password_hash TEXT NOT NULL CHECK (length(password_hash)>0),
        role TEXT NOT NULL DEFAULT 'player' CHECK (role IN ('player' , 'admin'))
    )",
    [],
    )?;
    Ok(())
}

pub fn insert_user(
    conn: &Connection,
    username: &str,
    password_hash: &StoredPasswordHash,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO users (username, password_hash, role) VALUES (?1, ?2, 'player')",
        params![username.trim(), password_hash.0],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_user_by_username(conn: &Connection, username: &str) -> Result<User> {
    let mut stmt =
        conn.prepare("SELECT id, username, password_hash, role FROM users WHERE username = ?1")?;
    stmt.query_row(params![username.trim()], |row| {
        let role_str: String = row.get(3)?;
        let role = UserRole::from_db_str(&role_str).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                format!("Ungültige Rolle in DB: {role_str}").into(),
            )
        })?;

        Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: StoredPasswordHash(row.get(2)?),
            role,
        })
    })
}

pub fn get_user_by_id(conn: &Connection, id: i64) -> Result<User> {
    let mut stmt =
        conn.prepare("SELECT id, username, password_hash, role FROM users WHERE id = ?1 ")?;
    stmt.query_row(params![id], |row| {
        let role_str: String = row.get(3)?;
        let role = UserRole::from_db_str(&role_str).ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                3,
                rusqlite::types::Type::Text,
                format!("Ungültige Rolle in DB: {role_str}").into(),
            )
        })?;

        Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            password_hash: StoredPasswordHash(row.get(2)?),
            role,
        })
    })
}

pub fn set_user_role(conn: &Connection, username: &str, role: UserRole) -> Result<bool> {
    let row_affected = conn.execute(
        "UPDATE users SET role = ?1 WHERE username = ?2",
        params![role.as_str(), username.trim()],
    )?;
    Ok(row_affected > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn memory_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        create_user_table(&conn).unwrap();
        conn
    }

    fn is_constraint_violation<T>(result: &Result<T>) -> bool {
        matches!(
            result,
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::ConstraintViolation
        )
    }

    #[test]
    fn password_hash_verifies_correct_password_and_rejects_wrong_one() {
        let hash = StoredPasswordHash::hash("sicheresPasswort123").unwrap();
        assert!(hash.verify("sicheresPasswort123"));
        assert!(!hash.verify("falschesPasswort"));
        assert!(!hash.verify(""));
    }

    #[test]
    fn same_password_produces_different_salted_hashes() {
        let hash1 = StoredPasswordHash::hash("campus2026").unwrap();
        let hash2 = StoredPasswordHash::hash("campus2026").unwrap();
        assert_ne!(hash1.0, hash2.0);
    }

    #[test]
    fn insert_and_get_user_defaults_to_player() {
        let conn = memory_db();
        let hash = StoredPasswordHash::hash("geheim123").unwrap();

        let id = insert_user(&conn, "  Lukas  ", &hash).unwrap();
        let user = get_user_by_username(&conn, "lukas").unwrap();

        assert_eq!(user.id, id);
        assert_eq!(user.username, "Lukas");
        assert_eq!(user.role, UserRole::Player);
        assert!(user.password_hash.verify("geheim123"));
    }

    #[test]
    fn duplicate_username_case_insensitive_is_rejected() {
        let conn = memory_db();
        let hash = StoredPasswordHash::hash("geheim123").unwrap();

        insert_user(&conn, "CampusHero", &hash).unwrap();
        let duplicate = insert_user(&conn, "campushero", &hash);

        assert!(is_constraint_violation(&duplicate));
    }

    #[test]
    fn too_short_or_blank_username_is_rejected() {
        let conn = memory_db();
        let hash = StoredPasswordHash::hash("geheim123").unwrap();

        assert!(is_constraint_violation(&insert_user(&conn, "ab", &hash)));
        assert!(is_constraint_violation(&insert_user(&conn, "   ", &hash)));
    }

    #[test]
    fn set_user_role_promotes_to_admin() {
        let conn = memory_db();
        let hash = StoredPasswordHash::hash("geheim123").unwrap();

        insert_user(&conn, "AdminUser", &hash).unwrap();
        assert!(set_user_role(&conn, "adminuser", UserRole::Admin).unwrap());

        let updated = get_user_by_username(&conn, "AdminUser").unwrap();
        assert_eq!(updated.role, UserRole::Admin);

        assert!(!set_user_role(&conn, "unbekannt", UserRole::Admin).unwrap());
    }
}
