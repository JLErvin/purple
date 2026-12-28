use crate::square::Square;

#[derive(Clone, Copy)]
pub struct Move(pub u16);

pub const QUIET: u16 = 0;
pub const DOUBLE_PUSH: u16 = 1;
pub const CASTLE_KING: u16 = 2;
pub const CASTLE_QUEEN: u16 = 3;
pub const CAPTURE: u16 = 4;
pub const EN_PASSANT: u16 = 5;
pub const PROMOTE_ROOK: u16 = 8;
pub const PROMOTE_KNIGHT: u16 = 9;
pub const PROMOTE_BISHOP: u16 = 10;
pub const PROMOTE_QUEEN: u16 = 11;

impl Move {
    pub fn new(from: Square, to: Square, flags: u16) -> Self {
        Move(from as u16 | (to as u16) << 6 | flags << 12)
    }
}
