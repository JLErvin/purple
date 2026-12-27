use std::ops::{Index, IndexMut};

use crate::bitboard::BitBoard;

pub enum Color {
    White,
    Black,
}

pub enum PieceType {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
}

// Index with `as usize`, not a `match`: the cast compiles to a plain load with
// no bounds check, while a `match` becomes a chain of compares.
impl Index<Color> for [BitBoard; 2] {
    type Output = BitBoard;

    fn index(&self, color: Color) -> &BitBoard {
        &self[color as usize]
    }
}

impl IndexMut<Color> for [BitBoard; 2] {
    fn index_mut(&mut self, color: Color) -> &mut BitBoard {
        &mut self[color as usize]
    }
}

impl Index<PieceType> for [BitBoard; 6] {
    type Output = BitBoard;

    fn index(&self, piece: PieceType) -> &BitBoard {
        &self[piece as usize]
    }
}

impl IndexMut<PieceType> for [BitBoard; 6] {
    fn index_mut(&mut self, piece: PieceType) -> &mut BitBoard {
        &mut self[piece as usize]
    }
}
