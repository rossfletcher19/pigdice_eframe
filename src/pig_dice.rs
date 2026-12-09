use egui::Ui;
use rand::Rng;
use serde::{Deserialize, Serialize};
/// We derive Deserialize/Serialize so we can persist app state on shutdown.
/// // if we add new fields, give them default values when deserializing old state
///
#[derive(Serialize, Deserialize, Clone)]
pub struct Player {
    name: String,
    total_score: u32,
    turn_score: u32,
}

/// The last game function the player triggered, shown under "Last function called".
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LastCall {
    RollDie(u8),
    Hold,
    Reset,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    players: [Player; 2],
    current_player: usize,
    last_call: Option<LastCall>,
    game_over: bool,
    message: String,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    pub fn new() -> Self {
        Self {
            players: [
                Player {
                    name: "Player 1".into(),
                    total_score: 0,
                    turn_score: 0,
                },
                Player {
                    name: "Player 2".into(),
                    total_score: 0,
                    turn_score: 0,
                },
            ],
            current_player: 0,
            last_call: None,
            game_over: false,
            message: "Welcome to Pig Dice!".into(),
        }
    }

    pub fn roll_die() -> u8 {
        rand::thread_rng().gen_range(1..=6)
    }

    pub fn take_turn(&mut self) {
        self.apply_roll(Self::roll_die());
    }

    /// Applies a die roll for the current player. Split out from `take_turn` so it can be tested.
    fn apply_roll(&mut self, roll: u8) {
        if self.game_over {
            return;
        }

        self.last_call = Some(LastCall::RollDie(roll));

        if roll == 1 {
            self.players[self.current_player].turn_score = 0;
            self.message = format!(
                "{} rolled a 1! Turn over.",
                self.players[self.current_player].name
            );
            self.next_player();
        } else {
            self.players[self.current_player].turn_score += roll as u32;
            self.message = format!(
                "{} rolled a {}.",
                self.players[self.current_player].name, roll
            );
        }
    }

    pub fn hold(&mut self) {
        if self.game_over {
            return;
        }

        self.last_call = Some(LastCall::Hold);
        let player = &mut self.players[self.current_player];
        player.total_score += player.turn_score;
        player.turn_score = 0;

        if player.total_score >= 100 {
            self.game_over = true;
            self.message = format!("{} wins with {} points!", player.name, player.total_score);
        } else {
            self.message = format!("{} holds. Total: {}.", player.name, player.total_score);
            self.next_player();
        }
    }

    pub fn next_player(&mut self) {
        self.current_player = (self.current_player + 1) % 2;
    }

    pub fn reset(&mut self) {
        *self = Self::new();
        self.last_call = Some(LastCall::Reset);
    }

    /// Text for the "Last function called" line.
    pub fn last_call_text(&self) -> String {
        match self.last_call {
            None => "None yet. Press Roll or Hold.".to_owned(),
            Some(LastCall::RollDie(roll)) => format!("roll_die() -> {roll}"),
            Some(LastCall::Hold) => "hold()".to_owned(),
            Some(LastCall::Reset) => "reset()".to_owned(),
        }
    }
}

pub fn pig_dice(ui: &mut Ui, gamestate: &mut GameState) {
    // Pig Dice Game
    ui.heading("Pig Dice Game");
    ui.label(gamestate.message.clone());

    for (i, player) in gamestate.players.iter().enumerate() {
        ui.group(|ui| {
            ui.label(format!("{}: {} points", player.name, player.total_score));
            if i == gamestate.current_player {
                ui.label(format!("Current turn score: {}", player.turn_score));
            }
        });
    }

    if !gamestate.game_over {
        ui.horizontal(|ui| {
            if ui.button("Roll").clicked() {
                gamestate.take_turn();
            }
            if ui.button("Hold").clicked() {
                gamestate.hold();
            }
        });
    } else if ui.button("Restart Game").clicked() {
        gamestate.reset();
    }

    ui.separator();
    ui.label("Last function called:");
    ui.code(gamestate.last_call_text());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roll_die_is_between_1_and_6() {
        for _ in 0..1000 {
            assert!((1..=6).contains(&GameState::roll_die()));
        }
    }

    #[test]
    fn rolling_adds_to_turn_score() {
        let mut g = GameState::new();
        g.apply_roll(4);
        g.apply_roll(5);
        assert_eq!(g.players[0].turn_score, 9);
        assert_eq!(g.current_player, 0);
        assert_eq!(g.last_call, Some(LastCall::RollDie(5)));
    }

    #[test]
    fn last_call_text_matches_what_was_called() {
        let mut g = GameState::new();
        assert_eq!(g.last_call_text(), "None yet. Press Roll or Hold.");

        g.apply_roll(5);
        assert_eq!(g.last_call_text(), "roll_die() -> 5");

        // Holding must replace the old roll, not keep showing it.
        g.hold();
        assert_eq!(g.last_call_text(), "hold()");

        g.apply_roll(1);
        assert_eq!(g.last_call_text(), "roll_die() -> 1");

        g.reset();
        assert_eq!(g.last_call_text(), "reset()");

        // Once the game is over, rolls and holds are ignored, so the display doesn't change.
        g.players[0].total_score = 100;
        g.game_over = true;
        g.apply_roll(3);
        g.hold();
        assert_eq!(g.last_call_text(), "reset()");
    }

    #[test]
    fn rolling_a_one_loses_turn_score_and_passes_turn() {
        let mut g = GameState::new();
        g.apply_roll(6);
        g.apply_roll(1);
        assert_eq!(g.players[0].turn_score, 0);
        assert_eq!(g.players[0].total_score, 0);
        assert_eq!(g.current_player, 1);
    }

    #[test]
    fn hold_banks_turn_score_and_passes_turn() {
        let mut g = GameState::new();
        g.apply_roll(6);
        g.hold();
        assert_eq!(g.players[0].total_score, 6);
        assert_eq!(g.players[0].turn_score, 0);
        assert_eq!(g.current_player, 1);
        assert!(!g.game_over);
    }

    #[test]
    fn reaching_100_wins_and_stops_play() {
        let mut g = GameState::new();
        g.players[0].total_score = 98;
        g.apply_roll(2);
        g.hold();
        assert!(g.game_over);
        assert_eq!(g.current_player, 0);
        assert_eq!(g.message, "Player 1 wins with 100 points!");

        // No more rolls or holds once the game is over.
        g.apply_roll(5);
        g.hold();
        assert_eq!(g.players[0].total_score, 100);
        assert_eq!(g.players[0].turn_score, 0);
    }

    #[test]
    fn reset_starts_a_new_game() {
        let mut g = GameState::new();
        g.players[1].total_score = 50;
        g.current_player = 1;
        g.game_over = true;
        g.reset();
        assert_eq!(g.players[1].total_score, 0);
        assert_eq!(g.current_player, 0);
        assert!(!g.game_over);
    }

    #[test]
    fn old_saved_state_with_extra_or_missing_fields_still_loads() {
        // Saved by the previous version, which had a `label` field and no `game_over`.
        let saved = r#"(players:((name:"A",total_score:10,turn_score:0),
            (name:"B",total_score:20,turn_score:0)),
            current_player:1,last_roll:3,message:"hi",label:"Hello!!!")"#;
        let g: GameState = ron::from_str(saved).unwrap();
        assert_eq!(g.players[1].total_score, 20);
        assert_eq!(g.current_player, 1);
        assert!(!g.game_over);
        // The old `last_roll` field is ignored; nothing shows as called yet.
        assert_eq!(g.last_call, None);

        // And the current format round-trips.
        let reloaded: GameState = ron::from_str(&ron::to_string(&g).unwrap()).unwrap();
        assert_eq!(reloaded.players[0].total_score, 10);
    }
}
