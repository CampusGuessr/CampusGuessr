#![allow(dead_code)]
use campusguessr_db::FileEntry;
use campusguessr_db::{load_all, open_read_only};
use serde::{Deserialize, Serialize};
use std::path::Path;

const DB_PATH: &str = "campusguessr.db";
const PHOTO_DIR: &str = "data/photos";

#[derive(Clone, Copy, Deserialize, Serialize)]
pub struct LatLng {
    pub lat: f64,
    pub lng: f64,
}

pub struct Location {
    pub file_path: Box<Path>,
    pub coords: LatLng,
}

fn to_location(entry: FileEntry, photo_dir: &Path) -> Location {
    Location {
        file_path: photo_dir.join(&entry.file_name).into_boxed_path(),
        coords: LatLng {
            lat: entry.latitude,
            lng: entry.longitude,
        },
    }
}
fn load_locations(db_path: &Path, photo_dir: &Path) -> Result<Vec<Location>, String> {
    let conn = open_read_only(db_path).map_err(|error| error.to_string())?;
    let entries = load_all(&conn)
        .map_err(|error| format!("Einträge konnten nicht gelesen werden: {error}"))?;
    let mut locations = Vec::new();
    for entry in entries {
        locations.push(to_location(entry, photo_dir));
    }
    Ok(locations)
}

pub fn get_locations() -> Vec<Location> {
    load_locations(Path::new(DB_PATH), Path::new(PHOTO_DIR))
        .expect("Fotos konnten nicht geladen werden")
}

#[cfg(test)]
mod tests {
    use super::*;
    use campusguessr_db::{init_database, insert_file, open_admin};
    use std::path::PathBuf;
    fn temp_db(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "campusguessr_server_{}_{}.db",
            name,
            std::process::id()
        ));
        let _ = std::fs::remove_file(&path);
        path
    }
    #[test]
    fn to_location_builds_path_and_coordinates() {
        let entry = FileEntry {
            id: 1,
            file_name: "image001.jpeg".to_string(),
            latitude: 48.15183,
            longitude: 11.582684,
            attributes: "".to_string(),
        };

        let location = to_location(entry, Path::new("data/photos"));

        assert_eq!(&*location.file_path, Path::new("data/photos/image001.jpeg"));
        assert_eq!(location.coords.lat, 48.15183);
        assert_eq!(location.coords.lng, 11.582684);
    }
    #[test]
    fn load_locations_returns_all_entries_with_paths_and_coordinates() {
        let db = temp_db("load_ok");
        init_database(&db).unwrap();
        let conn = open_admin(&db).unwrap();
        insert_file(&conn, "a.jpeg", 1.2, 3.4, "").unwrap();
        insert_file(&conn, "b.jpeg", 5.6, 7.8, "").unwrap();

        let locations = load_locations(&db, Path::new("data/photos")).unwrap();

        assert_eq!(locations.len(), 2);
        assert_eq!(&*locations[0].file_path, Path::new("data/photos/a.jpeg"));
        assert_eq!(locations[0].coords.lat, 1.2);
        assert_eq!(locations[0].coords.lng, 3.4);
        assert_eq!(&*locations[1].file_path, Path::new("data/photos/b.jpeg"));
        assert_eq!(locations[1].coords.lat, 5.6);
        assert_eq!(locations[1].coords.lng, 7.8);
    }

    #[test]
    fn load_locations_fails_for_missing_database() {
        let db = temp_db("load_missing");

        let result = load_locations(&db, Path::new("data/photos"));

        assert!(result.is_err());
    }
    #[test]
    fn get_locations_reads_the_real_database() {
        let locations = get_locations();

        assert!(!locations.is_empty());
    }
}
