/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use rand::RngExt;
use super::cell::{ Color, COLOR_BITS };
use super::state::{ GameState };

/// Selects a color to play next for the given player
/// 
/// @param state - the current state of the game
/// @return the color to play next
pub fn select_color(state: GameState) -> Color {
    let len = state.board.len();
    let lower_color = state.board.get_cell_by_index(0) & COLOR_BITS;
    let upper_color = state.board.get_cell_by_index(len - 1) & COLOR_BITS;
    let mut color_list = vec![];

    for color in 0..state.board.get_colors() {
        if color != lower_color && color != upper_color {
            color_list.push(color);
        }
    }

    let mut rng = rand::rng();
    let random_color_index = rng.random_range(0..color_list.len());
    color_list[random_color_index]
}