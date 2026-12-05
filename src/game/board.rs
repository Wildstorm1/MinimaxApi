/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use rand::RngExt;
use serde::{ Serialize, Deserialize };
use std::collections::{ HashMap, HashSet };
use std::sync::LazyLock;
use std::marker::PhantomData;
use super::coordinate::Coordinate;

/// Alias for a player
pub type Player = u8;

/// Alias for a color
pub type Color = u8;

/// Mask for bits which encode the color
pub const COLOR_BITS: u8 = 0b00001111;

/// Bits to shift the mask to access packed data
pub const COLOR_BITS_SHIFT: u8 = 4;

/// Mask for bits which encode the current player
pub const PLAYER_BITS: u8 = 0b00000011;

/// Bits to shift the maxk to access packed data
pub const PLAYER_BITS_SHIFT: u8 = 2;

/// The maximum number of colors possible
pub const MAX_COLORS: u8 = COLOR_BITS;

/// Minimum number of colors needed for an exclusive square board
const MIN_EXCLUSIVE_SQUARE_BOARD_COLORS: u8 = 5;

/// Minimum number of colors needed for an exclusive hexagon board
const MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS: u8 = 7;

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
pub struct Board {
    shape: GameType,
    colors: u8,
    rows: u8,
    columns: u8,
    data: Vec<Color>,
    players: Vec<Player>,
}

impl Board {
    /// @return the number of cells in the board
    #[inline]
    pub fn len(&self) -> u16 {
        self.rows as u16 * self.columns as u16
    }

    /// @return the number of colors in the board
    #[inline]
    pub fn get_colors(&self) -> u8 {
        self.colors
    }

    /// @return the shape of cells in the board
    #[inline]
    pub fn get_shape(&self) -> GameType {
        self.shape
    }

    /// @return the number of rows in the board
    #[inline]
    pub fn get_rows(&self) -> u8 {
        self.rows
    }

    /// @return the number of columns in the board
    #[inline]
    pub fn get_columns(&self) -> u8 {
        self.columns
    }

    /// Sets the player at index i to value
    /// 
    /// @param i - the index whose cell to set\
    /// @param value - the value to set the player of the cell\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn set_player_by_index(&mut self, i: u16, value: Player) {
        if i as usize >= self.len() as usize {
            panic!("index out of range of board");
        }

        let real_index = (i / 4) as usize;
        let position = (i % 4) as usize;

        let clear_player = self.players[real_index] & !(PLAYER_BITS << (PLAYER_BITS_SHIFT as usize * position));
        self.players[real_index] = clear_player | (value << (PLAYER_BITS_SHIFT as usize * position));
    }

    /// Sets the color of the cell at index i to value
    /// 
    /// @param i - the index whose cell to set\
    /// @param value - the value to set the cell to\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn set_color_by_index(&mut self, i: u16, value: Color) {
        if i as usize >= self.len() as usize {
            panic!("index out of range of board");
        }

        let real_index = (i / 2) as usize;
        let position = (i % 2) as usize;

        let clear_color = self.data[real_index] & !(COLOR_BITS << (COLOR_BITS_SHIFT as usize * position));
        self.data[real_index] = clear_color | (value << (COLOR_BITS_SHIFT as usize * position));
    }

    /// Sets the player at the given coordinate
    /// 
    /// @param coord - the coordinate whose cell to set\
    /// @param value - the value to set the cell to\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn set_player_by_coordinate(&mut self, coord: Coordinate, value: Player) {
        let i = coord.to_index(self.columns);

        if i >= self.len() as usize {
            panic!("coordinate out of range of board");
        }

        self.set_player_by_index(i as u16, value)
    }

    /// Sets the color at the given coordinate
    /// 
    /// @param coord - the coordinate whose cell to set\
    /// @param value - the value to set the cell to\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn set_color_by_coordinate(&mut self, coord: Coordinate, value: Color) {
        let i = coord.to_index(self.columns);

        if i >= self.len() as usize {
            panic!("coordinate out of range of board");
        }

        self.set_color_by_index(i as u16, value)
    }

    /// Gets the player at index i
    /// 
    /// @param i - the index whose cell to get\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn get_player_by_index(&self, i: u16) -> Player {
        if i as usize >= self.len() as usize {
            panic!("index out of range of board");
        }

        let real_index = (i / 4) as usize;
        let position = (i % 4) as usize;

        let player_data = self.players[real_index] & (PLAYER_BITS << (PLAYER_BITS_SHIFT as usize * position));
        player_data >> (PLAYER_BITS_SHIFT as usize * position)
    }

    /// Gets the color  at index i
    /// 
    /// @param i - the index whose cell to get\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn get_color_by_index(&self, i: u16) -> Color {
        if i as usize >= self.len() as usize {
            panic!("index out of range of board");
        }

        let real_index = (i / 2) as usize;
        let position = (i % 2) as usize;

        let color_data = self.data[real_index] & (COLOR_BITS << (COLOR_BITS_SHIFT as usize * position));
        color_data >> (COLOR_BITS_SHIFT as usize * position)
    }

    /// Gets the player at the given coordinate
    /// 
    /// @param coord - the coordinate whose cell to get\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn get_player_by_coordinate(&self, coord: Coordinate) -> Player {
        let i = coord.to_index(self.columns);

        if i >= self.len() as usize {
            panic!("coordinate out of range of board");
        }

        self.get_player_by_index(i as u16)
    }
 
    /// Gets the color at the given coordinate
    /// 
    /// @param coord - the coordinate whose color to get\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn get_color_by_coordinate(&self, coord: Coordinate) -> Color {
        let i = coord.to_index(self.columns);

        if i >= self.len() as usize {
            panic!("coordinate out of range of board");
        }

        self.get_color_by_index(i as u16)
    }

    /// @return a new board builder
    pub fn builder() -> BoardBuilder<Unset, Unset, Unset> {
        BoardBuilder::new()
    }
}

/// Paints a board whose cells do not have touching colors. This version takes a
/// neighbor generator function to implement multiple types of grids
/// 
/// @param rows - the number of rows in the board\
/// @param columns - the number of columns in the board\
/// @param colors - the number of colors to paint with\
/// @param neighbors - a function that generates neighbors for a given coord
fn exclusive_painter(
    rows: u8,
    columns: u8,
    colors: u8,
    neighbors: impl Fn(&Coordinate) -> Vec<Coordinate>,
) -> Vec<Color> {
    let num_u8_needed = ((rows as usize * columns as usize) / 2) + ((rows as usize * columns as usize) % 2);
    let mut rng = rand::rng();
    let mut data = vec![ 0xFF; num_u8_needed ];
    let mut color_list = vec![];
    let mut exclude = HashSet::new();

    for y in 0..rows {
        for x in 0..columns {  
            let coord = Coordinate::new(x, y);
            exclude.clear();
            color_list.clear();

            for neighbor in neighbors(&coord) {
                if neighbor.x() < columns && neighbor.y() < rows {
                    let index = neighbor.to_index(columns);
                    let position = index % 2 as usize;
                    let color_data = data[index / 2];

                    exclude.insert(
                        (color_data & (COLOR_BITS << (COLOR_BITS_SHIFT as usize * position))) >>
                        (COLOR_BITS_SHIFT as usize * position)
                    );
                }
            }

            for color in 0..colors {
                if !exclude.contains(&color) {
                    color_list.push(color);
                }
            }

            let random_color_index = rng.random_range(0..color_list.len());
            let cur_index = coord.to_index(columns);
            let cur_position = cur_index % 2 as usize;
            let color_data = data[cur_index / 2];
            let chosen_color = color_list[random_color_index];

            let clear_color = color_data & !(COLOR_BITS << (COLOR_BITS_SHIFT as usize * cur_position));
            data[cur_index / 2] = clear_color | (chosen_color << (COLOR_BITS_SHIFT as usize * cur_position));
        }
    }

    data
}

/// Paints a square board whose cells do not have touching colors
/// 
/// @param rows - the number of rows in the board\
/// @param columns - the number of columns in the board\
/// @param colors - the number of colors to paint with\
/// @panics if rows or columns is zero or colors is not 2 <= colors < max_colors
fn exclusive_square_painter(
    rows: u8,
    columns: u8,
    colors: u8
) -> Vec<Color> {
    if rows == 0 || columns == 0 {
        panic!("Invalid board size");
    }

    if colors < MIN_EXCLUSIVE_SQUARE_BOARD_COLORS || colors > MAX_COLORS {
        panic!("Invalid number of colors");
    }

    exclusive_painter(
        rows,
        columns,
        colors,
        |coord: &Coordinate| coord.get_square_neighbors()
    )
}

/// Paints a hexagon board whose cells do not have touching colors
/// 
/// @param rows - the number of rows in the board\
/// @param columns - the number of columns in the board\
/// @param colors - the number of colors to paint with\
/// @panics if rows or columns is zero or colors is not 3 <= colors < max_colors
fn exclusive_hexagon_painter(
    rows: u8,
    columns: u8,
    colors: u8
) -> Vec<Color> {
    if rows == 0 || columns == 0 {
        panic!("Invalid board size");
    }

    if colors < MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS || colors > MAX_COLORS {
        panic!("Invalid number of colors");
    }

    exclusive_painter(
        rows,
        columns,
        colors,
        |coord: &Coordinate| coord.get_hexagon_neighbors()
    )
}

static SIZE_CONFIGS: LazyLock<HashMap<Size, (u8, u8)>> = LazyLock::new(|| {
    HashMap::from([
        (Size::Small, (7, 8)),
        (Size::Medium, (14, 16)),
        (Size::Large, (28, 32)),
    ])
});

static COLOR_CONFIGS: LazyLock<HashMap<GameType, u8>> = LazyLock::new(|| {
    HashMap::from([
        (GameType::Hexagon, 7),
        (GameType::Square, 6),
    ])
});

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone, Serialize, Deserialize)]
pub enum GameType {
    Hexagon,
    Square
}

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone, Serialize, Deserialize)]
pub enum Opponent {
    Human,
    AI
}

#[derive(Debug, PartialEq, Eq, Hash, Copy, Clone, Serialize, Deserialize)]
pub enum Size {
    Small,
    Medium,
    Large
}

pub struct Unset;
pub struct Set;

pub struct BoardBuilder<T, O, S> {
    game_type: Option<GameType>,
    opponent: Option<Opponent>,
    size: Option<Size>,
    _marker: PhantomData<(T, O, S)>
}

impl BoardBuilder<Unset, Unset, Unset> {
    /// @return a new board builder
    pub fn new() -> Self {
        Self {
            game_type: None,
            opponent: None,
            size: None,
            _marker: PhantomData,
        }
    }
}

impl <O, S> BoardBuilder<Unset, O, S> {
    /// Sets the game type
    /// 
    /// @param game_type - the game type to set\
    /// @return the builder to allow chaining\
    /// @required
    pub fn game_type(self, game_type: GameType) -> BoardBuilder<Set, O, S> {
        BoardBuilder {
            game_type: Some(game_type),
            opponent: self.opponent,
            size: self.size,
            _marker: PhantomData,
        }
    }
}

impl <T, S> BoardBuilder<T, Unset, S> {
    /// Sets the opponent
    /// 
    /// @param opponent - the opponent to set\
    /// @return the builder to allow chaining\
    /// @required
    pub fn opponent(self, opponent: Opponent) -> BoardBuilder<T, Set, S> {
        BoardBuilder {
            game_type: self.game_type,
            opponent: Some(opponent),
            size: self.size,
            _marker: PhantomData,
        }
    }
}

impl <T, O> BoardBuilder<T, O, Unset> {
    /// Sets the size
    /// 
    /// @param size - the size to set\
    /// @return the builder to allow chaining\
    /// @required
    pub fn size(self, size: Size) -> BoardBuilder<T, O, Set> {
        BoardBuilder {
            game_type: self.game_type,
            opponent: self.opponent,
            size: Some(size),
            _marker: PhantomData,
        }
    }
}

impl BoardBuilder<Set, Set, Set> {
    /// Builds the board given the set parameters
    /// 
    /// @return the new board
    pub fn build(self) -> Board {
        let game_type = self.game_type.unwrap();
        let (rows, columns) = SIZE_CONFIGS.get(&self.size.unwrap()).unwrap();
        let colors = COLOR_CONFIGS.get(&game_type).unwrap();

        let data = match game_type {
            GameType::Square => exclusive_square_painter(*rows, *columns, *colors),
            GameType::Hexagon => exclusive_hexagon_painter(*rows, *columns, *colors)
        };

        let num_cells = (*rows as usize * *columns as usize) / 4;

        Board {
            shape: game_type,
            colors: *colors,
            columns: *columns,
            rows: *rows,
            data: data,
            players: vec![0; num_cells],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_builder_builds() {
        let board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        assert!(board.get_rows() > 0);
        assert!(board.get_columns() > 0);
        assert!(board.get_colors() > 0);
        assert_eq!(board.len(), board.get_rows() as u16 * board.get_columns() as u16);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_color_by_index_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_color_by_index(0, 0x1);
        assert_eq!(board.get_color_by_index(0), 0x1);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_color_by_coordinate_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_color_by_coordinate(coord, 0x1);
        assert_eq!(board.get_color_by_coordinate(coord), 0x1);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_color_by_index_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_color_by_index(0, 0x1);
        assert_eq!(board.get_color_by_index(0), 0x1);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }

    #[test]
    fn board_set_color_by_coordinate_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_color_by_coordinate(coord, 0x1);
        assert_eq!(board.get_color_by_coordinate(coord), 0x1);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }

    #[test]
    fn board_set_player_by_index_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_player_by_index(0, 0x1);
        assert_eq!(board.get_player_by_index(0), 0x1);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_player_by_coordinate_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_player_by_coordinate(coord, 0x1);
        assert_eq!(board.get_player_by_coordinate(coord), 0x1);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_player_by_index_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_player_by_index(0, 0x1);
        assert_eq!(board.get_player_by_index(0), 0x1);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }

    #[test]
    fn board_set_player_by_coordinate_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_player_by_coordinate(coord, 0x1);
        assert_eq!(board.get_player_by_coordinate(coord), 0x1);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }

    #[test]
    #[should_panic(expected = "Invalid board size")]
    fn exclusive_square_painter_zero_rows() {
        exclusive_square_painter(0, 10, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);
    }

    #[test]
    #[should_panic(expected = "Invalid board size")]
    fn exclusive_square_painter_zero_columns() {
        exclusive_square_painter(10, 0, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);
    }

    #[test]
    #[should_panic(expected = "Invalid number of colors")]
    fn exclusive_square_painter_min_colors() {
        exclusive_square_painter(10, 10, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS - 1);
    }

    #[test]
    #[should_panic(expected = "Invalid number of colors")]
    fn exclusive_square_painter_max_colors() {
        exclusive_square_painter(10, 10, MAX_COLORS + 1);
    }

    #[test]
    #[should_panic(expected = "Invalid board size")]
    fn exclusive_hexagon_painter_zero_rows() {
        exclusive_hexagon_painter(0, 10, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);
    }

    #[test]
    #[should_panic(expected = "Invalid board size")]
    fn exclusive_hexagon_painter_zero_columns() {
        exclusive_hexagon_painter(10, 0, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);
    }

    #[test]
    #[should_panic(expected = "Invalid number of colors")]
    fn exclusive_hexagon_painter_min_colors() {
        exclusive_hexagon_painter(10, 10, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS - 1);
    }

    #[test]
    #[should_panic(expected = "Invalid number of colors")]
    fn exclusive_hexagon_painter_max_colors() {
        exclusive_hexagon_painter(10, 10, MAX_COLORS + 1);
    }

    #[test]
    fn board_hexagon_is_exclusive() {
        let board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        for y in 0..board.rows {
            for x in 0..board.columns {  
                let coord = Coordinate::new(x, y);
                let color = board.get_color_by_coordinate(coord);

                for neighbor in coord.get_hexagon_neighbors() {
                    if neighbor.x() < board.columns && neighbor.y() < board.rows {
                        let neighbor_color = board.get_color_by_coordinate(neighbor);
                        assert_ne!(color, neighbor_color);
                    }
                }
            }
        }
    }

    #[test]
    fn board_square_is_exclusive() {
        let board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        for y in 0..board.rows {
            for x in 0..board.columns {  
                let coord = Coordinate::new(x, y);
                let color = board.get_color_by_coordinate(coord);

                for neighbor in coord.get_square_neighbors() {
                    if neighbor.x() < board.columns && neighbor.y() < board.rows {
                        let neighbor_color = board.get_color_by_coordinate(neighbor);
                        assert_ne!(color, neighbor_color);
                    }
                }
            }
        }
    }
}