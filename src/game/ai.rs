/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use std::collections::HashMap;
use std::hash::Hash;
use super::cell::{ Color, COLOR_BITS };
use super::state::{ GameState };
use super::algorithm::{ score_board, apply_color_to_current_player };

/// Trait defines associated function which generates child states
pub trait MoveGenerator<S, M> {
    /// @param state - the state to return possible moves for
    /// @return a list of moves
    fn generate_moves(state: &S) -> Vec<M>;

    /// @param state - the state to apply the next move to
    /// @param next_move - the move to apply to the state
    /// @return the state after the move is applied
    fn apply_move(state: &S, next_move: M) -> S;
}

pub struct FillerMoveGenerator {}

impl MoveGenerator<GameState, Color> for FillerMoveGenerator {
    fn generate_moves(state: &GameState) -> Vec<Color> {
        let len = state.board.len();
        let lower_color = state.board.get_cell_by_index(0) & COLOR_BITS;
        let upper_color = state.board.get_cell_by_index(len - 1) & COLOR_BITS;
        let mut color_list = vec![];

        for color in 0..state.board.get_colors() {
            if color != lower_color && color != upper_color {
                color_list.push(color);
            }
        }

        color_list
    }

    fn apply_move(state: &GameState, next_move: Color) -> GameState {
        let mut next_state = state.clone();
        apply_color_to_current_player(&mut next_state, next_move);
        next_state
    }
}

/// Trait defines associated function which evaluates the huristic score of the game
pub trait ScoreGenerator<S> {
    /// @param state - the state to return the huristic score of
    /// @param depth - the current depth of the state
    /// @param max_depth - the cutoff depth not to go past
    /// @return the score of the game
    fn score_state(state: &S, depth: usize, max_depth: usize) -> i16;
}

pub struct FillerScoreGenerator {}

impl ScoreGenerator<GameState> for FillerScoreGenerator {
    fn score_state(state: &GameState, depth: usize, max_depth: usize) -> i16 {
        // Good terminal state, prefering nearer wins
        if state.winner_id == 1 {
            return i16::MAX - (depth as i16);
        }

        let (lower, upper) = score_board(&state.board);

        // Bad terminal state - eg upper claimed more than half the board
        if state.winner_id == 2 || upper > state.board.len() / 2 {
            return i16::MIN + (lower as i16) + (max_depth - depth) as i16;
        }

        (lower as i32 - upper as i32) as i16
    }
}

/// Trait defines associated function which evaluates if a game state is terminal
pub trait TerminalEvaluator<S> {
    /// @param state - the state to evaluate termianl status for
    /// @return true if the state is terminal, false otherwise
    fn is_terminal(state: &S) -> bool;
}

pub struct FillerTerminalEvaluator {}

impl TerminalEvaluator<GameState> for FillerTerminalEvaluator {
    fn is_terminal(state: &GameState) -> bool {
        state.winner_id != 0
    }
}

/// Implements the minimax algorithm for general game state. Only works for
/// the ai IE lower player is assumed to be the current player of state S
/// 
/// @param state - the state to get the best move of
/// @param max_depth - the maximum depth to explore in state space
/// @panics if max_depth is zero
/// @requires it to be the lower player (ais) turn
pub fn minimax_ai_select_color<
    S: Clone,
    M: Copy,
    T: TerminalEvaluator<S>,
    E: ScoreGenerator<S>,
    G: MoveGenerator<S, M>,
>(
    state: S,
    max_depth: usize,
) -> M {
    if max_depth == 0 {
        panic!("Depth must be larger than zero");
    }

    let mut stack = vec![];
    let mut results = vec![];

    stack.push((state, None, 0, None));

    while !stack.is_empty() {
        let (cur_state, game_move, depth, num_children) = stack.pop().unwrap();

        if T::is_terminal(&cur_state) || depth == max_depth {
            results.push((game_move, E::score_state(&cur_state, depth, max_depth)));
            continue;
        }

        if num_children.is_none() {
            let children = G::generate_moves(&cur_state);

            stack.push((cur_state.clone(), game_move, depth, Some(children.len())));

            for child_move in children {
                let child_state = G::apply_move(&cur_state, child_move);
                stack.push((child_state, Some(child_move), depth + 1, None));
            }
        } else {
            let mut best_score = if depth % 2 == 0 { i16::MIN } else { i16::MAX };
            let mut best_move = None;

            for _i in 0..num_children.unwrap() {
                let (child_move, child_score) = results.pop().unwrap();

                if depth % 2 == 0 && child_score >= best_score {
                    best_score = child_score;
                    best_move = child_move;
                } else if depth % 2 == 1 && child_score <= best_score {
                    best_score = child_score;
                    best_move = child_move;
                }
            }

            if stack.is_empty() {
                results.push((best_move, best_score));
            } else {
                results.push((game_move, best_score));
            }
        }
    }

    let (best_move, score) = results.pop().unwrap();
    return best_move.unwrap();
}

/// Implements alpha beta pruning for minimax algorithm for general game state. Only works for
/// the ai IE lower player is assumed to be the current player of state S
/// 
/// @param state - the state to get the best move of
/// @param max_depth - the maximum depth to explore in state space
/// @panics if max_depth is zero
/// @requires it to be the lower player (ais) turn
pub fn alpha_beta_ai_select_color<
    S: Clone,
    M: Copy,
    T: TerminalEvaluator<S>,
    E: ScoreGenerator<S>,
    G: MoveGenerator<S, M>,
>(
    state: S,
    max_depth: usize,
) -> M {
    if max_depth == 0 {
        panic!("Depth must be larger than zero");
    }

    let mut stack = vec![];
    let mut results = vec![];

    stack.push((state, None, 0, None, i16::MIN, i16::MAX, i16::MIN, None));

    while !stack.is_empty() {
        let (cur_state, game_move, depth, mut moves_state, mut alpha, mut beta, mut best_score, mut best_move) = stack.pop().unwrap();

        if T::is_terminal(&cur_state) || depth == max_depth {
            results.push((game_move, E::score_state(&cur_state, depth, max_depth)));
            continue;
        }

        if moves_state.is_none() {
            let mut moves = G::generate_moves(&cur_state);

            let init_best = if depth % 2 == 0 { i16::MIN } else { i16::MAX };
            let child_move = moves[0];
            let child_state = G::apply_move(&cur_state, child_move);

            stack.push((cur_state, game_move, depth, Some((moves, 1)), alpha, beta, init_best, None));
            stack.push((child_state, Some(child_move), depth + 1, None, alpha, beta, i16::MIN, None));
        } else {
            let (moves, idx) = moves_state.unwrap();
            let (child_move, child_score) = results.pop().unwrap();

            if depth % 2 == 0 {
                if best_move.is_none() || child_score > best_score {
                    best_score = child_score;
                    best_move = child_move;
                }
                alpha = alpha.max(best_score);
            } else {
                if best_move.is_none() || child_score < best_score {
                    best_score = child_score;
                    best_move = child_move;
                }
                beta = beta.min(best_score);
            }

            if alpha < beta && idx < moves.len() {
                let next_move = moves[idx];
                let child_state = G::apply_move(&cur_state, next_move);

                stack.push((cur_state, game_move, depth, Some((moves, idx + 1)), alpha, beta, best_score, best_move));
                stack.push((child_state, Some(next_move), depth + 1, None, alpha, beta, i16::MIN, None));
            } else {
                if stack.is_empty() {
                    results.push((best_move, best_score));
                } else {
                    results.push((game_move, best_score));
                }
            }
        }
    }

    let (best_move, score) = results.pop().unwrap();
    return best_move.unwrap();
}

/// Implements alpha beta pruning with a transposition table for minimax algorithm
/// for general game state. Only works for the ai IE lower player is assumed to be
/// the current player of state S
/// 
/// @param state - the state to get the best move of
/// @param max_depth - the maximum depth to explore in state space
/// @panics if max_depth is zero
/// @requires it to be the lower player (ais) turn
pub fn transposition_ai_select_color<
    S: Clone + Hash + Eq + PartialEq,
    M: Copy,
    T: TerminalEvaluator<S>,
    E: ScoreGenerator<S>,
    G: MoveGenerator<S, M>,
>(
    state: S,
    max_depth: usize,
) -> M {
    if max_depth == 0 {
        panic!("Depth must be larger than zero");
    }

    let mut state_cache = HashMap::new();
    let mut stack = vec![];
    let mut results = vec![];

    stack.push((state, None, 0, None, i16::MIN, i16::MAX, i16::MIN, None));

    while !stack.is_empty() {
        let (cur_state, game_move, depth, moves_state, mut alpha, mut beta, mut best_score, mut best_move) = stack.pop().unwrap();

        if moves_state.is_none() {
            let key = (cur_state.clone(), depth);

            if state_cache.contains_key(&key) {
                let (entry_score, entry_move) = *state_cache.get(&key).unwrap();

                if stack.is_empty() {
                    results.push((entry_move, entry_score));
                } else {
                    results.push((game_move, entry_score));
                }

                continue;
            }
        }

        if T::is_terminal(&cur_state) || depth == max_depth {
            let score = E::score_state(&cur_state, depth, max_depth);
            state_cache.insert((cur_state, depth), (score, None));
            results.push((game_move, score));
            continue;
        }

        if moves_state.is_none() {
            let mut moves = G::generate_moves(&cur_state);
            moves.reverse();

            let init_best = if depth % 2 == 0 { i16::MIN } else { i16::MAX };
            let child_move = moves[0];
            let child_state = G::apply_move(&cur_state, child_move);

            stack.push((cur_state, game_move, depth, Some((moves, 1)), alpha, beta, init_best, None));
            stack.push((child_state, Some(child_move), depth + 1, None, alpha, beta, i16::MIN, None));
        } else {
            let (moves, idx) = moves_state.unwrap();
            let (child_move, child_score) = results.pop().unwrap();

            if depth % 2 == 0 {
                if best_move.is_none() || child_score > best_score {
                    best_score = child_score;
                    best_move = child_move;
                }
                alpha = alpha.max(best_score);
            } else {
                if best_move.is_none() || child_score < best_score {
                    best_score = child_score;
                    best_move = child_move;
                }
                beta = beta.min(best_score);
            }

            if alpha < beta && idx < moves.len() {
                let next_move = moves[idx];
                let child_state = G::apply_move(&cur_state, next_move);

                stack.push((cur_state, game_move, depth, Some((moves, idx + 1)), alpha, beta, best_score, best_move));
                stack.push((child_state, Some(next_move), depth + 1, None, alpha, beta, i16::MIN, None));
            } else {
                if alpha < beta {
                    state_cache.insert((cur_state, depth), (best_score, best_move));
                }

                if stack.is_empty() {
                    results.push((best_move, best_score));
                } else {
                    results.push((game_move, best_score));
                }
            }
        }
    }

    let (best_move, score) = results.pop().unwrap();
    return best_move.unwrap();
}