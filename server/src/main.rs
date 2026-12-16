mod data;
mod game;
mod routes;
mod state;

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{game::round_manager, state::AppState};
use campusguessr_db::sessions::open;

const LOCATION_INDEX_KEY: &str = "index";

#[derive(Serialize, Deserialize, Default)]
struct LocationIndex(usize);

#[tokio::main]
async fn main() {
    //get data from database
    let locations = data::get_locations();
    let sessions_db = open(Path::new("sessions.db")).expect("could not open session database");
    //create roundmanager
    let rmanager = round_manager::RoundManager::new(locations);
    let state = AppState::new(
        rmanager.expect("no locations in location_vector"),
        sessions_db,
    );

    // this uses the old syntax and should be deleted, keeping it right now for reference
    //    let session_store = MemoryStore::default();
    //    let session_layer = SessionManagerLayer::new(session_store)
    //        .with_secure(false)
    //        .with_expiry(Expiry::OnInactivity(Duration::days(1)));

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
