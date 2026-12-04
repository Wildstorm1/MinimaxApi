/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use serde::{ Serialize, Deserialize };
use std::collections::HashMap;
use std::sync::LazyLock;
use std::marker::PhantomData;
use super::generation::{ exclusive_square_painter, exclusive_hexagon_painter };
use super::coordinate::Coordinate;
use super::cell::Cell;

#[derive(Debug, Serialize, Deserialize, Clone, Hash, Eq, PartialEq)]
pub struct Board {
    shape: GameType,
    colors: u8,
    rows: u8,
    columns: u8,
    data: Vec<Cell>,
}

impl Board {
    /// @return the number of cells in the board
    #[inline]
    pub fn len(&self) -> u16 {
        self.data.len() as u16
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

    /// Sets the cell at index i to value
    /// 
    /// @param i - the index whose cell to set\
    /// @param value - the value to set the cell to\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn set_cell_by_index(&mut self, i: u16, value: Cell) {
        if i as usize >= self.data.len() {
            panic!("index out of range of board");
        }

        self.data[i as usize] = value;
    }

    /// Sets the cell at the given coordinate
    /// 
    /// @param coord - the coordinate whose cell to set\
    /// @param value - the value to set the cell to\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn set_cell_by_coordinate(&mut self, coord: Coordinate, value: Cell) {
        let i = coord.to_index(self.columns);

        if i >= self.data.len() {
            panic!("coordinate out of range of board");
        }

        self.data[i] = value;
    }

    /// Gets the cell at index i to value
    /// 
    /// @param i - the index whose cell to get\
    /// @panics if i is outside the size of the board
    #[inline]
    pub fn get_cell_by_index(&self, i: u16) -> Cell {
        if i as usize >= self.data.len() {
            panic!("index out of range of board");
        }

        self.data[i as usize]
    }

    /// Gets the cell at the given coordinate
    /// 
    /// @param coord - the coordinate whose cell to get\
    /// @panics if coord is outside the size of the board
    #[inline]
    pub fn get_cell_by_coordinate(&self, coord: Coordinate) -> Cell {
        let i = coord.to_index(self.columns);

        if i >= self.data.len() {
            panic!("coordinate out of range of board");
        }

        self.data[i]
    }

    /// @return a new board builder
    pub fn builder() -> BoardBuilder<Unset, Unset, Unset> {
        BoardBuilder::new()
    }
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

        Board {
            shape: game_type,
            colors: *colors,
            columns: *columns,
            rows: *rows,
            data: data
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
    fn board_set_cell_by_index_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_cell_by_index(0, 0xFF);
        assert_eq!(board.get_cell_by_index(0), 0xFF);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_cell_by_coordinate_square() {
        let mut board = Board::builder()
            .game_type(GameType::Square)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_cell_by_coordinate(coord, 0xFF);
        assert_eq!(board.get_cell_by_coordinate(coord), 0xFF);
        assert_eq!(board.get_shape(), GameType::Square);
    }

    #[test]
    fn board_set_cell_by_index_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        board.set_cell_by_index(0, 0xFF);
        assert_eq!(board.get_cell_by_index(0), 0xFF);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }

    #[test]
    fn board_set_cell_by_coordinate_hexagon() {
        let mut board = Board::builder()
            .game_type(GameType::Hexagon)
            .opponent(Opponent::AI)
            .size(Size::Small)
            .build();

        let coord = Coordinate::new(0, 0);
        board.set_cell_by_coordinate(coord, 0xFF);
        assert_eq!(board.get_cell_by_coordinate(coord), 0xFF);
        assert_eq!(board.get_shape(), GameType::Hexagon);
    }
}