mod bitboard;
mod color;
mod move_gen;
mod move_list;
mod mv;
mod piece;
mod position;
mod square;

use crate::position::Position;

fn main() {
    let p = Position::default_pos();
    println!("{:?}", p);
}
