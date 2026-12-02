/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use super::cell::{ PLAYER_SHIFT, PLAYER_BITS, COLOR_BITS };
use super::coordinate::{ Coordinate };
use super::board::{ Board, GameType };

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
    color: u8,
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