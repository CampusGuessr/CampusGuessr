use argon2::{
    password_hash::{PasswordHasher, PasswordVerifier, phc::PasswordHash},
    Argon2
};

#[derive(Clone, PartialEq, Eq)]
pub struct StoredPasswordHash(pub String);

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


#[cfg(test)]
use super::*;

mod test{
    
}
#[test]
fn correct_password_verifies(){
    //let StoredPasswordHash = "12345678";

}
