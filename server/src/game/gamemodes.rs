use serde::{Deserialize, Serialize};
pub const ROUND_AMOUNT: usize = 3;

#[derive(Serialize, Deserialize)]
pub struct MultipleRounds {
    rounds: Vec<usize>,
    current_round: usize,
    point_total: usize,
}

impl MultipleRounds {
    pub fn new(rounds: Vec<usize>) -> Self {
        Self {
            rounds,
            current_round: 0,
            point_total: 0,
        }
    }

    pub fn get_current_picture(&self) -> Option<usize> {
        self.rounds.get(self.current_round).copied()
    }

    pub fn record_guess(&mut self, points: usize) -> bool {
        if self.current_round < self.rounds.len() {
            self.point_total += points;
            self.current_round += 1;
            return true;
        }
        false
    }

    pub fn get_score(&self) -> usize {
        self.point_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn play_all_rounds() {
        let mut game = MultipleRounds::new(vec![3, 5, 7]);

        assert!(game.record_guess(5000));
        assert_eq!(game.get_current_picture(), Some(5));

        assert!(game.record_guess(5000));
        assert_eq!(game.get_current_picture(), Some(7));

        assert!(game.record_guess(5000));
        assert_eq!(game.get_current_picture(), None);
        assert_eq!(game.get_score(), 15000);
    }

    #[test]
    fn record_guess_after_game_end() {
        let mut game = MultipleRounds::new(vec![3]);

        assert!(game.record_guess(5000));
        assert!(!game.record_guess(100));

        assert_eq!(game.get_score(), 5000);
    }

    #[test]
    fn start_at_first_picture() {
        let game = MultipleRounds::new(vec![3, 5, 7]);

        assert_eq!(game.get_current_picture(), Some(3));
        assert_eq!(game.get_score(), 0);
    }
}
