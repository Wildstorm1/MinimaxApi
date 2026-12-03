/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use rand::RngExt;
use super::cell::{ Color, PLAYER_SHIFT, PLAYER_BITS, COLOR_BITS };
use super::coordinate::{ Coordinate };
use super::board::{ Board, GameType };
use super::state::{ GameState };

/// Applies a turn on an exclusive board
/// 
/// @param board - the board to apply a turn on\
/// @param player - the player taking a turn\
/// @param color - the color the player selected\
/// @requires the board to be exclusive, ie no two unclaimed neighboring cells
/// have the same color\
/// @panics if player >= 2 or color >= board.get_colors()
pub fn apply_turn_on_exclusive_board(
    board: &mut Board,
    player: u8,
    color: Color,
) {
    if player >= 2 {
        panic!("Invalid player code, must be < 2");
    }

    if color >= board.get_colors() {
        panic!("Invalid color code");
    }

    let player_code = (player + 1) << PLAYER_SHIFT;

    for index in 0..board.len() {
        let cell = board.get_cell_by_index(index);

        if cell & PLAYER_BITS == player_code {
            board.set_cell_by_index(index, player_code | color);
            continue;
        }

        let coord = Coordinate::from_index(index, board.get_columns());
        let neighbors;

        if board.get_shape() == GameType::Square {
            neighbors = coord.get_square_neighbors();
        } else {
            neighbors = coord.get_hexagon_neighbors();
        }

        let is_neighboring_territory = neighbors.iter().any(|neighbor_coord| {
            if neighbor_coord.x() < board.get_columns() && neighbor_coord.y() < board.get_rows() {
                let neighbor_cell = board.get_cell_by_coordinate(*neighbor_coord);

                (neighbor_cell & PLAYER_BITS) == player_code
            } else {
                false
            }
        });

        if is_neighboring_territory && (cell & COLOR_BITS) == color && (cell & PLAYER_BITS) == 0 {
            board.set_cell_by_index(index, player_code | color);
        }
    }
}

/// Applies the color to the current player
/// 
/// @param game_state - the game state to apply a color to\
/// @param color - the color to apply
pub fn apply_color_to_current_player(
    game_state: &mut GameState,
    color: Color,
) {
    let current_player = game_state.player_turn;

    apply_turn_on_exclusive_board(&mut game_state.board, current_player, color);
    game_state.player_turn = 1 - current_player;
    game_state.winner_id = compute_winner_id(&game_state.board);
}

/// Scores the given board for both players
/// 
/// @param board - the board to score\
/// @return (player 0, player 1) scores
pub fn score_board(
    board: &Board,
) -> (u16, u16) {
    let mut lower_player_score = 0;
    let mut upper_player_score = 0;

    for index in 0..board.len() {
        let cell = board.get_cell_by_index(index);
        let player = (cell & PLAYER_BITS) >> PLAYER_SHIFT;

        if player == 1 {
            lower_player_score += 1;
        } else if player == 2 {
            upper_player_score += 1;
        }
    }

    (lower_player_score, upper_player_score)
}

/// Returns 0 if there is no winner, 3 for a draw, and 1 or 2
/// representing the winning player index
/// 
/// @param board - the board to compute a winner for\
/// @return 0-3 for the winning state
pub fn compute_winner_id(
  board: &Board,
) -> u8 {
  let (lower_score, upper_score) = score_board(&board);

  if lower_score + upper_score < board.len() {
    return 0;
  }

  if lower_score == upper_score {
    return 3;
  } else if lower_score >= upper_score {
    return 1;
  } else {
    return 2;
  }
}

/// Selects a color to play next for the given player
/// 
/// @param state - the current state of the game\
/// @return the color to play next
pub fn select_random_color(state: GameState) -> Color {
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

#[cfg(test)]
mod tests {
    use super::super::board::{ Opponent, Size };
    use super::*;

    #[test]
    fn changes_color_of_player_cells() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let start_cell = board.get_cell_by_index(0) | (1 << PLAYER_SHIFT);
        board.set_cell_by_index(0, start_cell);
        let color_choice = board.get_cell_by_index(1) & COLOR_BITS;

        apply_turn_on_exclusive_board(&mut board, 0, color_choice);

        let new_starting_cell_color = board.get_cell_by_index(0) & COLOR_BITS;
        assert_eq!(color_choice, new_starting_cell_color);
    }

    #[test]
    fn changes_player_of_neighbor_cell() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let start_cell = board.get_cell_by_index(0) | (1 << PLAYER_SHIFT);
        board.set_cell_by_index(0, start_cell);
        let color_choice = board.get_cell_by_index(1) & COLOR_BITS;

        apply_turn_on_exclusive_board(&mut board, 0, color_choice);

        let new_neighbor_player = board.get_cell_by_index(1) >> PLAYER_SHIFT;
        assert_eq!(new_neighbor_player, 1);
    }

    #[test]
    fn score_players() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let start_cell = board.get_cell_by_index(0) | (1 << PLAYER_SHIFT);
        board.set_cell_by_index(0, start_cell);
        let color_choice = board.get_cell_by_index(1) & COLOR_BITS;

        apply_turn_on_exclusive_board(&mut board, 0, color_choice);

        let (lps, ups) = score_board(&board);
        assert!(lps >= 2);
        assert_eq!(ups, 0);
    }
}