/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use serde::{ Serialize, Deserialize };
use super::board::Board;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameState {
    pub player_turn: u8,
    pub board: Board,
}