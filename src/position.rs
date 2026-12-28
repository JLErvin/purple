use std::fmt;

use crate::bitboard::*;
use crate::color::Color::{self, Black, White};
use crate::piece::PieceType;

#[repr(C, align(64))]
pub struct Position {
    pub pieces: [BitBoard; 6],
    pub colors: [BitBoard; 2],
}

impl Position {
    pub fn default_pos() -> Self {
        let mut colors = [0; 2];
        colors[Color::White] = RANK_1 | RANK_2;
        colors[Color::Black] = RANK_7 | RANK_8;

        let back_ranks = RANK_1 | RANK_8;

        let mut pieces = [0; 6];
        pieces[PieceType::Pawn] = RANK_2 | RANK_7;
        pieces[PieceType::Rook] = back_ranks & (FILE_A | FILE_H);
        pieces[PieceType::Knight] = back_ranks & (FILE_B | FILE_G);
        pieces[PieceType::Bishop] = back_ranks & (FILE_C | FILE_F);
        pieces[PieceType::Queen] = back_ranks & FILE_D;
        pieces[PieceType::King] = back_ranks & FILE_E;

        Position { pieces, colors }
    }

    pub fn empty(&self) -> BitBoard {
        !(self.colors[White] | self.colors[Black])
    }

    fn char_at(&self, sq: BitBoard) -> char {
        let piece = [
            (self.pieces[PieceType::Pawn], 'p'),
            (self.pieces[PieceType::Rook], 'r'),
            (self.pieces[PieceType::Knight], 'n'),
            (self.pieces[PieceType::Bishop], 'b'),
            (self.pieces[PieceType::Queen], 'q'),
            (self.pieces[PieceType::King], 'k'),
        ]
        .into_iter()
        .find(|(bb, _)| bb & sq != 0)
        .map(|(_, c)| c);

        match (
            piece,
            self.colors[Color::White] & sq != 0,
            self.colors[Color::Black] & sq != 0,
        ) {
            (None, false, false) => '.',
            (Some(c), true, false) => c.to_ascii_uppercase(),
            (Some(c), false, true) => c,
            _ => '?',
        }
    }
}

impl fmt::Debug for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f)?;
        for rank in (0..8).rev() {
            write!(f, "{} ", rank + 1)?;
            for file in 0..8 {
                let sq = 1 << (rank * 8 + file);
                write!(f, " {}", self.char_at(sq))?;
            }
            writeln!(f)?;
        }
        write!(f, "   a b c d e f g h")
    }
}
