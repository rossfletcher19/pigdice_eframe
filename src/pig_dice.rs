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

#[derive(Serialize, Deserialize)]
pub struct GameState {
    players: [Player; 2],
    current_player: usize,
    last_roll: u8,
    game_over: bool,
    message: String,
    label: String,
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
            last_roll: 0,
            game_over: false,
            message: "Welcome to Pig Dice!".into(),
            label: "Hello!!!".to_owned(),
        }
    }

    pub fn roll_die() -> u8 {
        rand::thread_rng().gen_range(1..=6)
    }

    pub fn take_turn(&mut self) {
        if self.game_over {
            return;
        }

        let roll = Self::roll_die();
        self.last_roll = roll;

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
    }
}

pub fn pig_dice(ui: &mut Ui, gamestate: &mut GameState) {
    // Pig Dice Game
    ui.heading("Pig Dice Game");
    ui.label(gamestate.message.clone());

    for (i, player) in &mut gamestate.players.iter().enumerate() {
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
    } else {
        if ui.button("Restart Game").clicked() {
            gamestate.reset();
        }
    }

    ui.separator();
    ui.label("Function Called:");
    let code_string = if gamestate.last_roll == 0 {
        "fn roll_die() -> u8 { rand::thread_rng().gen_range(1..=6) }".to_string()
    } else {
        format!("roll_die() -> {}", gamestate.last_roll)
    };

    ui.code(code_string);
}
