mod position;
mod bitboard;
mod color;
mod piece;
mod move_gen;

use crate::position::Position;

fn main() {
    let p = Position::default_pos();
    println!("{:?}", p);
}
