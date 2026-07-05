#![cfg_attr(not(test), no_std)]
//! 四分之一无限二维字符地图。纯数据，不碰帧缓冲。

use font::{Char, SPACE};

const COLS: usize = 128;
const ROWS: usize = 64;

#[derive(Clone, Copy)]
pub struct Cell {
    pub ch: Char,
    pub fg: u8,
}

impl Cell {
    const EMPTY: Self = Self { ch: SPACE, fg: 0 };
}

pub struct TextCanvas {
    cells: [[Cell; COLS]; ROWS],
    col_lens: [usize; ROWS],
    pub col: usize,
    pub row: usize,
}

impl TextCanvas {
    pub const fn new() -> Self {
        Self {
            cells: [[Cell::EMPTY; COLS]; ROWS],
            col_lens: [0; ROWS],
            col: 0,
            row: 0,
        }
    }

    pub fn put(&mut self, ch: Char, fg: u8) {
        if self.col >= COLS {
            return;
        }
        self.cells[self.row][self.col] = Cell { ch, fg };
        if self.col >= self.col_lens[self.row] {
            self.col_lens[self.row] = self.col + 1;
        }
        self.col += 1;
    }

    pub fn get(&self, col: usize, row: usize) -> Cell {
        if row < ROWS && col < self.col_lens[row] {
            self.cells[row][col]
        } else {
            Cell::EMPTY
        }
    }

    pub fn col_len(&self, row: usize) -> usize {
        if row < ROWS {
            self.col_lens[row]
        } else {
            0
        }
    }

    pub fn newline(&mut self) {
        self.col = 0;
        if self.row + 1 < ROWS {
            self.row += 1;
        }
    }

    #[allow(dead_code)]
    pub fn at_last_row(&self) -> bool {
        self.row + 1 >= ROWS
    }
}
