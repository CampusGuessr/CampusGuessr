use crate::{
    data::{LatLng, Location},
    game::round_manager::{self, RoundManager},
};
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct AppState {
    pub roundmanager: Arc<Mutex<RoundManager>>,
}

impl AppState {
    pub fn new(roundmanager: round_manager::RoundManager) -> Self {
        Self {
            roundmanager: Arc::new(Mutex::new(roundmanager)),
        }
    }
}
