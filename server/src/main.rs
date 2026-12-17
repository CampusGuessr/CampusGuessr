mod data;
mod game;
mod middleware;
mod routes;
mod state;

use std::path::PathBuf;

use crate::{game::round_manager, state::AppState};

#[tokio::main]
async fn main() {
    //get data from database
    let locations = data::get_locations();

    let db_path = PathBuf::from("campusguessr.db");
    campusguessr_db::init_database(&db_path).expect("Datenbank konnte nicht initialisiert werden");

    //create roundmanager
    let rmanager = round_manager::RoundManager::new(locations);

    //initialize server
    let state = AppState::new(
        rmanager.expect("no locations in location_vector"),
        db_path
        );

    let app = routes::app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();

    println!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
