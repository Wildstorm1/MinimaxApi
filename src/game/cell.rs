/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

/// Alias for a cell
pub type Cell = u8;

/// Alias for a color
pub type Color = u8;

/// Mask for bits which encode the cell color
pub const COLOR_BITS: Cell = 0b00111111;

/// Mask for bits which encode the current player
pub const PLAYER_BITS: Cell = 0b11000000;

/// Amount to shift a number to place it
pub const PLAYER_SHIFT: usize = 6;

/// The maximum number of colors possible
pub const MAX_COLORS: u8 = COLOR_BITS;