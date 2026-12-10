use std::process::id;

use argon2::{
    Argon2, password_hash::{self, PasswordHasher, PasswordVerifier, phc::PasswordHash},
};

use rusqlite::{params, Connection, Result, Row};

#[derive(Clone, PartialEq, Eq)]
pub struct StoredPasswordHash(pub String);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UserRole {
    Player,
    Admin
}

impl UserRole {
     pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Player => "player",
            UserRole::Admin => "admin",
        }
     }

     pub fn from_str(value: &str) -> Option<Self> {
        match value {
            "player"    => Some(UserRole::Player),
            "admin"     => Some(UserRole::Admin),
            _           => None,
        }
    }
}

impl StoredPasswordHash{
    pub fn hash(plain: &str) -> Result<Self,argon2::password_hash::Error>{
        let argon2 = Argon2::default();
        let hash = argon2
            .hash_password(plain.as_bytes())?
            .to_string();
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
        role TEXT NOT NULL DEFAULT 'player' CHECK (role IN ('player' , 'admin'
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
    conn.execute("INSERT INTO user (username, parsed_hash, role) VALUES (?1, ?2, 'player'",
     params![username.trim(), password_hash.0],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn get_user_by_username(conn: &Connection, username: &str) -> Result<User> {
    let mut stmt = conn.prepare(
        "SELECT id, username, password_hash, role FROM users WHERE username = ?1",
    )?;
    stmt.query_row(params![username.trim()], |row|{
        let role_str: String = row.get(3)?;
        let role = UserRole::from_str(&role_str).ok_or_else(||{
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

pub fn set_user_role(conn: &Connection, username: &str, role: UserRole) -> Result<bool>{
    let row_affected = conn.execute(
        "UPDATE user SET role = ?1 WHERE username = ?2", 
        params![role.as_str(), username.trim()],
    )?;
    Ok(row_affected > 0)
}

#[cfg(test)]
use super::*;

mod test{
    
}
#[test]
fn correct_password_verifies(){
    //let StoredPasswordHash = "12345678";

}