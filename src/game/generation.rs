/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use std::collections::HashSet;
use rand::RngExt;
use super::coordinate::{ Coordinate };
use super::cell::{ Cell, MAX_COLORS };

/// Minimum number of colors needed for an exclusive square board
const MIN_EXCLUSIVE_SQUARE_BOARD_COLORS: u8 = 5;

/// Minimum number of colors needed for an exclusive hexagon board
const MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS: u8 = 7;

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
) -> Vec<Cell> {
    let mut rng = rand::rng();
    let mut data = vec![ MAX_COLORS + 1; rows as usize * columns as usize ];
    let mut color_list = vec![];
    let mut exclude = HashSet::new();

    for x in 0..rows {
        for y in 0..columns {
            let coord = Coordinate::new(x, y);
            exclude.clear();
            color_list.clear();

            for neighbor in neighbors(&coord) {
                if neighbor.x() < rows && neighbor.y() < columns {
                    exclude.insert(data[neighbor.to_index(columns)]);
                }
            }

            for color in 0..colors {
                if !exclude.contains(&color) {
                    color_list.push(color);
                }
            }

            let random_color_index = rng.random_range(0..color_list.len());
            data[coord.to_index(columns)] = color_list[random_color_index];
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
pub fn exclusive_square_painter(
    rows: u8,
    columns: u8,
    colors: u8
) -> Vec<Cell> {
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
pub fn exclusive_hexagon_painter(
    rows: u8,
    columns: u8,
    colors: u8
) -> Vec<Cell> {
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn exclusive_square_painter_expected_length() {
        let data = exclusive_square_painter(1, 1, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);
        assert_eq!(data.len(), 1);

        let data = exclusive_square_painter(2, 2, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);
        assert_eq!(data.len(), 4);

        let data = exclusive_square_painter(3, 3, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);
        assert_eq!(data.len(), 9);
    }

    #[test]
    fn exclusive_square_painter_is_exclusive() {
        let rows = 25;
        let columns = 25;
        let data = exclusive_square_painter(rows, columns, MIN_EXCLUSIVE_SQUARE_BOARD_COLORS);

        for x in 0..rows {
            for y in 0..columns {
                let coord = Coordinate::new(x, y);
                let cell_color = data[coord.to_index(columns)];

                for neighbor in coord.get_square_neighbors() {
                    if neighbor.x() >= rows || neighbor.y() >= columns {
                        continue;
                    }

                    let neighbor_color = data[neighbor.to_index(columns)];
                    assert_ne!(cell_color, neighbor_color);
                }
            }
        }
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
    fn exclusive_hexagon_painter_expected_length() {
        let data = exclusive_hexagon_painter(1, 1, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);
        assert_eq!(data.len(), 1);

        let data = exclusive_hexagon_painter(2, 2, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);
        assert_eq!(data.len(), 4);

        let data = exclusive_hexagon_painter(3, 3, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);
        assert_eq!(data.len(), 9);
    }

    #[test]
    fn exclusive_hexagon_painter_is_exclusive() {
        let rows = 25;
        let columns = 25;
        let data = exclusive_hexagon_painter(rows, columns, MIN_EXCLUSIVE_HEXAGON_BOARD_COLORS);

        for x in 0..rows {
            for y in 0..columns {
                let coord = Coordinate::new(x, y);
                let cell_color = data[coord.to_index(columns)];

                for neighbor in coord.get_hexagon_neighbors() {
                    if neighbor.x() >= rows || neighbor.y() >= columns {
                        continue;
                    }

                    let neighbor_color = data[neighbor.to_index(columns)];
                    assert_ne!(cell_color, neighbor_color);
                }
            }
        }
    }
}