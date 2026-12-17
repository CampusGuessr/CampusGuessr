use crate::game::round_manager::{self, RoundManager};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

#[derive(Clone)]
pub struct AppState {
    pub roundmanager: Arc<Mutex<RoundManager>>,
    pub db_path: PathBuf,
    pub auth_limiter: Arc<Semaphore>,
}

impl AppState {
    pub fn new(roundmanager: round_manager::RoundManager, db_path: PathBuf) -> Self {
        Self {
            roundmanager: Arc::new(Mutex::new(roundmanager)),
            db_path,
            auth_limiter: Arc::new(Semaphore::new(3)),
        }
    }
}
