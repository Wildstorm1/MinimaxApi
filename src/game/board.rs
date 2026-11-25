/* Copyright (C) 2026 Charles Nitschke montyn09@gmail.com All Rights Reserved */

use serde::{ Serialize, Deserialize };

#[derive(Debug, Serialize, Deserialize)]
pub struct Board {
    rows: u8,
    columns: u8,
    data: Vec<u8>,
}

impl Board {
    /// @return the number of rows in the board
    #[inline]
    pub fn get_rows(&self) -> u8 {
        self.rows
    }

    /// @return the number of columns in the board
    #[inline]
    pub fn get_columns(&self)  -> u8 {
        self.columns
    }
}