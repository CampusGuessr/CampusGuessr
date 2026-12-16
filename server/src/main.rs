mod data;
mod game;
mod routes;
mod state;

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{game::round_manager, state::AppState};
use campusguessr_db::sessions::open;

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

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
