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
    pub fn new() -> Self {
        //example location right now,
        //later add start point & real location vector
        let example_location: Location = Location {
            file_path: Path::new("data/photos/example.jpg").into(),
            coords: LatLng {
                lat: 10.10,
                lng: 20.20,
            },
        };
        let example_location_vec: Vec<Location> = vec![example_location];
        let roundmanager = round_manager::RoundManager::new(example_location_vec);
        Self {
            roundmanager: Arc::new(Mutex::new(roundmanager)),
        }
    }
}
