/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use serde::{ Serialize, Deserialize };
use super::board::Board;

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
pub struct GameState {
    pub player_turn: u8,
    pub winner_id: u8,
    pub board: Board,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Player {
    pub is_ai: bool,
    pub avatar: String,
    pub player_id: String,
    pub connection_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Room {
    pub state: GameState,
    pub connections: Vec<Player>,
}