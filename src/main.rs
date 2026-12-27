mod position;
mod bitboard;
mod piece;

use crate::position::Position;

fn main() {
    let p = Position::default_pos();
    println!("{:?}", p);
}
