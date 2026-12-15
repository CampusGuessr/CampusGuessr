mod data;
mod game;
mod middleware;
mod routes;
mod state;

use time::Duration;

use serde::{Deserialize, Serialize};
use tower_sessions::{Expiry, MemoryStore, SessionManagerLayer};

use crate::{game::round_manager, state::AppState};

const LOCATION_INDEX_KEY: &str = "index";

#[derive(Serialize, Deserialize, Default)]
struct LocationIndex(usize);

#[tokio::main]
async fn main() {
    //get data from database
    let locations = data::get_locations();
    //create roundmanager
    let rmanager = round_manager::RoundManager::new(locations);
    let state = AppState::new(rmanager.expect("no locations in location_vector"));

    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_secure(false)
        .with_expiry(Expiry::OnInactivity(Duration::days(1)));

    let app = routes::app(state, session_layer);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
