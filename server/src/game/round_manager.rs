#![allow(dead_code)]
use crate::data::{LatLng, Location};
use crate::game::scoring::{self, GuessResults};
use anyhow::{self, bail};
use fastrand::Rng;

pub struct Round<'a> {
    location: &'a Location,
}

impl Round<'_> {
    pub fn get_location(&self) -> &Location {
        self.location
    }

    pub fn evaluate_guess(&self, guessed_coords: LatLng) -> GuessResults {
        scoring::evaluate_guess(self.location.coords, guessed_coords)
    }
}

pub struct RoundManager {
    locations: Vec<Location>,
    //    location_index: usize,
    rand: Rng,
}

impl RoundManager {
    pub fn new(locations: Vec<Location>) -> anyhow::Result<Self> {
        if locations.is_empty() {
            bail!("Locations is empty");
        }

        Ok(RoundManager {
            locations,
            //           location_index: 0,
            rand: Rng::with_seed(80085),
        })
    }

    pub fn get_locations(&self) -> &Vec<Location> {
        &self.locations
    }

    //    pub fn get_location_index(&self) -> usize {
    //        self.location_index
    //    }

    pub fn get_rand(&self) -> &Rng {
        &self.rand
    }

    pub fn get_current_round(&self, location_index: usize) -> Round<'_> {
        Round {
            location: &self.locations[location_index],
        }
    }

    pub fn increment_location_index(&mut self, location_index: usize) -> usize {
        (location_index + 1) % self.locations.len()
    }

    pub fn randomize_location_index(&mut self) -> usize {
        self.rand.usize(0..self.locations.len())
    }

    pub fn multiple_random_rounds(&mut self, amount: usize) -> Option<Vec<usize>> {
        let rounds = self
            .rand
            .choose_multiple(0..self.get_locations().len(), amount);

        if rounds.len() < amount {
            return None;
        }

        Some(rounds)
    }
}
