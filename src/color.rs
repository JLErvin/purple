use std::ops::{Index, IndexMut};

use crate::bitboard::BitBoard;

pub enum Color {
    White,
    Black,
}

pub trait Side {
    const US: Color;
    const THEM: Color = <Self::Them as Side>::US;
    type Them: Side;
}

pub struct White;
pub struct Black;

impl Side for White {
    const US: Color = Color::White;
    type Them = Black;
}

impl Side for Black {
    const US: Color = Color::Black;
    type Them = White;
}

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
