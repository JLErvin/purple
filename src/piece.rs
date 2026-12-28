use std::ops::{Index, IndexMut};

use crate::bitboard::BitBoard;

pub enum PieceType {
    Pawn,
    Rook,
    Knight,
    Bishop,
    Queen,
    King,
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
