/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
pub struct Coordinate {
    x: u8,
    y: u8,
}

/// Map of square neighbor offsets
const SQUARE_NEIGHBORS: [(i8, i8); 4] = [
    (1, 0), (-1, 0), (0, 1), (0, -1)
];

/// Map of hexagon neighbor offsets
const HEXAGON_NEIGHBORS: [[(i8, i8); 6]; 2] = [
    [(1,  0), (1, -1), (0, -1), (-1, -1), (-1,  0), (0, 1)], // even cols
    [(1, 1), (1,  0), (0, -1), (-1,  0), (-1, 1), (0, 1)], // odd cols
];

impl Coordinate {
    /// Creates a new coordinate from x,y componenets
    /// 
    /// @param x - the x component of the coordinate\
    /// @param y - the y component of the coordinate\
    /// @return the new
    pub fn new(x: u8, y: u8) -> Self {
        Self {
            x: x,
            y: y
        }
    }

    /// Converts the coordinate to an index on a board of the given size
    /// 
    /// @param columns - the number of columns on the board to index\
    /// @return the equivalent index for the given coordinate\
    /// @panics if columns is 0 or if x >= columns
    pub fn to_index(&self, columns: u8) -> usize {
        if columns == 0 {
            panic!("columns can not be zero");
        }

        if self.x >= columns {
            panic!("x >= columns");
        }

        self.y as usize * columns as usize + self.x as usize
    }

    /// Converts the given index into a coordinate on a board of the given size
    /// This function will only correctly work when x, y is within a u8, otherwise
    /// the coordinate components will silently experience an overflow
    /// 
    /// Incorrect Example:
    /// i - 65279, columns: 3 -> the y component will be larger than u8::MAX
    /// 
    /// @param i - the index to convert to a coordinate\
    /// @param columns - the number of columns on the board to index\
    /// @return the equivalent coordinate for the given index\
    /// @panics if columns is 0
    pub fn from_index(i: u16, columns: u8) -> Self {
        if columns == 0 {
            panic!("columns can not be zero");
        }

        Self {
            x: (i % columns as u16) as u8,
            y: (i / columns as u16) as u8
        }
    }

    /// Returns a list of valid neighbors assuming the coordinate is
    /// for a board containing square cells
    /// 
    /// @return a list of neighboring coordinates
    pub fn get_square_neighbors(&self) -> Vec<Coordinate> {
        let mut neighbors = vec![];

        SQUARE_NEIGHBORS.iter().for_each(|offset| {
            if (self.x == 0 && offset.0 < 0) || (self.x == u8::MAX && offset.0 > 0) {
                return;
            }

            if (self.y == 0 && offset.1 < 0) || (self.y == u8::MAX && offset.1 > 0) {
                return;
            }

            neighbors.push(Coordinate {
                x: self.x.saturating_add_signed(offset.0),
                y: self.y.saturating_add_signed(offset.1),
            });
        });

        return neighbors;
    }

    /// Returns a list of valid neighbors assuming the coordinate is
    /// for a board containing hexagonal cells
    /// 
    /// @return a list of neighboring coordinates
    pub fn get_hexagon_neighbors(&self) -> Vec<Coordinate> {
        let mut neighbors = vec![];
        let parity = self.x & 1;

        HEXAGON_NEIGHBORS[parity as usize].iter().for_each(|offset| {
            if (self.x == 0 && offset.0 < 0) || (self.x == u8::MAX && offset.0 > 0) {
                return;
            }

            if (self.y == 0 && offset.1 < 0) || (self.y == u8::MAX && offset.1 > 0) {
                return;
            }

            neighbors.push(Coordinate {
                x: self.x.saturating_add_signed(offset.0),
                y: self.y.saturating_add_signed(offset.1),
            });
        });

        return neighbors;
    }

    /// @return the x component of the coordinate
    #[inline]
    pub fn x(&self) -> u8 {
        self.x
    }

    /// @return the y component of the coordinate
    #[inline]
    pub fn y(&self) -> u8 {
        self.y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_has_components() {
        let coord = Coordinate::new(10, 8);

        assert_eq!(coord.x(), 10);
        assert_eq!(coord.y(), 8);
    }

    #[test]
    #[should_panic(expected = "columns can not be zero")]
    fn to_index_zero_column() {
        let coord = Coordinate::new(0, 0);

        coord.to_index(0);
    }

    #[test]
    fn to_index_zero() {
        let coord = Coordinate::new(0, 0);

        assert_eq!(coord.to_index(1), 0);
        assert_eq!(coord.to_index(u8::MAX), 0);
    }

    #[test]
    #[should_panic(expected = "x >= columns")]
    fn to_index_larger_x() {
        let coord = Coordinate::new(u8::MAX, u8::MAX);

        assert_eq!(coord.to_index(1), 0);
    }

    #[test]
    #[should_panic(expected = "x >= columns")]
    fn to_index_equal_x() {
        let coord = Coordinate::new(u8::MAX, u8::MAX);

        assert_eq!(coord.to_index(u8::MAX), 0);
    }

    #[test]
    fn to_index_max() {
        let coord = Coordinate::new(u8::MAX - 1, u8::MAX);

        assert_eq!(coord.to_index(u8::MAX), 65279);
    }

    #[test]
    fn to_index() {
        let coord = Coordinate::new(9, 10);
        assert_eq!(coord.to_index(10), 109);

        let coord = Coordinate::new(0, 10);
        assert_eq!(coord.to_index(10), 100);

        let coord = Coordinate::new(9, 9);
        assert_eq!(coord.to_index(10), 99);

        let coord = Coordinate::new(0, 9);
        assert_eq!(coord.to_index(10), 90);

        let coord = Coordinate::new(9, 1);
        assert_eq!(coord.to_index(10), 19);

        let coord = Coordinate::new(0, 1);
        assert_eq!(coord.to_index(10), 10);

        let coord = Coordinate::new(9, 0);
        assert_eq!(coord.to_index(10), 9);

        let coord = Coordinate::new(0, 0);
        assert_eq!(coord.to_index(10), 0);
    }

    #[test]
    #[should_panic(expected = "columns can not be zero")]
    fn from_index_zero_column() {
        Coordinate::from_index(10, 0);
    }

    #[test]
    fn from_index_zero() {
        let coord = Coordinate::from_index(0, u8::MAX);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), 0);

        let coord = Coordinate::from_index(0, 1);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), 0);
    }

    #[test]
    fn from_index_max() {
        let coord = Coordinate::from_index(0, u8::MAX);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), 0);

        let coord = Coordinate::from_index((u8::MAX - 1) as u16, u8::MAX);
        assert_eq!(coord.x(), u8::MAX - 1);
        assert_eq!(coord.y(), 0);

        let coord = Coordinate::from_index(u8::MAX as u16, u8::MAX);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), 1);

        let coord = Coordinate::from_index(65279, u8::MAX);
        assert_eq!(coord.x(), u8::MAX - 1);
        assert_eq!(coord.y(), u8::MAX);
    }

    #[test]
    fn from_index_min() {
        let coord = Coordinate::from_index(0, 1);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), 0);

        let coord = Coordinate::from_index((u8::MAX - 1) as u16, 1);
        assert_eq!(coord.x(), 0);
        assert_eq!(coord.y(), u8::MAX - 1);
    }

    #[test]
    fn get_square_neighbors_corner_boundary() {
        let coord = Coordinate::new(0, 0);
        assert_eq!(coord.get_square_neighbors().len(), 2);

        let coord = Coordinate::new(u8::MAX, 0);
        assert_eq!(coord.get_square_neighbors().len(), 2);

        let coord = Coordinate::new(0, u8::MAX);
        assert_eq!(coord.get_square_neighbors().len(), 2);

        let coord = Coordinate::new(u8::MAX, u8::MAX);
        assert_eq!(coord.get_square_neighbors().len(), 2);
    }

    #[test]
    fn get_square_neighbors_edge_boundary() {
        let coord = Coordinate::new(u8::MAX / 2, 0);
        assert_eq!(coord.get_square_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX, u8::MAX / 2);
        assert_eq!(coord.get_square_neighbors().len(), 3);

        let coord = Coordinate::new(0, u8::MAX / 2);
        assert_eq!(coord.get_square_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX / 2, u8::MAX);
        assert_eq!(coord.get_square_neighbors().len(), 3);
    }

    #[test]
    fn get_square_neighbors_center() {
        let coord = Coordinate::new(u8::MAX / 2, u8::MAX / 2);
        assert_eq!(coord.get_square_neighbors().len(), 4);
    }

    #[test]
    fn get_hexagon_neighbors_corner_boundary() {
        let coord = Coordinate::new(0, 0);
        assert_eq!(coord.get_hexagon_neighbors().len(), 2);

        let coord = Coordinate::new(u8::MAX, 0);
        assert_eq!(coord.get_hexagon_neighbors().len(), 3);

        let coord = Coordinate::new(0, u8::MAX);
        assert_eq!(coord.get_hexagon_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX, u8::MAX);
        assert_eq!(coord.get_hexagon_neighbors().len(), 2);
    }

    #[test]
    fn get_hexagon_neighbors_edge_boundary() {
        let coord = Coordinate::new(u8::MAX / 2, 0);
        assert_eq!(coord.get_hexagon_neighbors().len(), 5);

        let coord = Coordinate::new(u8::MAX / 2 - 1, 0);
        assert_eq!(coord.get_hexagon_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX / 2 + 1, 0);
        assert_eq!(coord.get_hexagon_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX, u8::MAX / 2);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(u8::MAX, u8::MAX / 2 - 1);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(u8::MAX, u8::MAX / 2 + 1);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(0, u8::MAX / 2);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(0, u8::MAX / 2 - 1);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(0, u8::MAX / 2 + 1);
        assert_eq!(coord.get_hexagon_neighbors().len(), 4);

        let coord = Coordinate::new(u8::MAX / 2, u8::MAX);
        assert_eq!(coord.get_hexagon_neighbors().len(), 3);

        let coord = Coordinate::new(u8::MAX / 2 - 1, u8::MAX);
        assert_eq!(coord.get_hexagon_neighbors().len(), 5);

        let coord = Coordinate::new(u8::MAX / 2 + 1, u8::MAX);
        assert_eq!(coord.get_hexagon_neighbors().len(), 5);
    }

    #[test]
    fn get_hexagon_neighbors_center() {
        let coord = Coordinate::new(u8::MAX / 2, u8::MAX / 2);
        assert_eq!(coord.get_hexagon_neighbors().len(), 6);
    }
}