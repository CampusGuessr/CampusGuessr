mod data;
mod game;
mod routes;
mod state;

use campusguessr_db::{load_all, open_read_only};
use data::{LatLng, Location};

use crate::{game::round_manager, state::AppState};
use std::path::Path;

#[tokio::main]
async fn main() {
    //initialize database
    let db = open_read_only(Path::new("campusguessr.db"))
        .expect("database not found, run cargo run -p db-admin -- init");
    let entries =
        load_all(&db).expect("could not load database, run cargo run -p db-admin -- init");

    let location_vector: Vec<Location> = entries
        .into_iter()
        .map(|entry| Location {
            file_path: Path::new("data/photos")
                .join(entry.file_name)
                .into_boxed_path(),
            coords: LatLng {
                lat: entry.latitude,
                lng: entry.longitude,
            },
        })
        .collect();

    if location_vector.is_empty() {
        panic!("No Locations given");
    }

    //create roundmanager
    let rmanager = round_manager::RoundManager::new(location_vector);

    //initialize server
    let state = AppState::new(rmanager);

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
