use crate::bitboard::{BitBoard, FILE_A, FILE_H, RANK_1, RANK_3, RANK_6, RANK_8};
use crate::color::{Color, Side};
use crate::move_list::MoveList;
use crate::mv::{
    CAPTURE, DOUBLE_PUSH, Move, PROMOTE_BISHOP, PROMOTE_KNIGHT, PROMOTE_QUEEN, PROMOTE_ROOK, QUIET,
};
use crate::piece::PieceType::{King, Pawn};
use crate::position::Position;
use crate::square::Square;

#[cfg(test)]
mod tests;

pub fn pawn_moves<S: Side>(
    pos: &Position,
    pin_straight: BitBoard,
    pin_diag: BitBoard,
    check_mask: BitBoard,
    mv_list: &mut MoveList,
) {
    pawn_pushes::<S>(pos, pin_straight | pin_diag, check_mask, mv_list);
    pawn_captures::<S>(pos, pin_straight, pin_diag, check_mask, mv_list);
}

/// Generate and record all _legal_ pawn pushes.
///
/// A pawn _push_ is any pawn move which does not result in capturing a piece.
/// It includes both single and double pawn moves as well as promotions.
///
/// A move is considered legal if it follows all normal rules of the game _and_
/// it does not leave the king in check (i.e., it is not a pseudo-legal move).
pub fn pawn_pushes<S: Side>(
    pos: &Position,
    pinned: BitBoard,
    check_mask: BitBoard,
    mv_list: &mut MoveList,
) {
    let empty = pos.empty();
    let our_king = pos.colors[S::US] & pos.pieces[King];
    let king_file = FILE_A << (our_king.trailing_zeros() % 8);
    // A pinned pawn can push iff it is on the same file as the king
    let our_pawns = pos.colors[S::US] & pos.pieces[Pawn] & (!pinned | king_file);

    let single_push = empty
        & match S::US {
            Color::White => our_pawns << 8,
            Color::Black => our_pawns >> 8,
        };

    let double_push = empty
        & match S::US {
            Color::White => (single_push & RANK_3) << 8,
            Color::Black => (single_push & RANK_6) >> 8,
        };

    let single_offset = match S::US {
        Color::White => 8,
        Color::Black => -8,
    };
    let double_offset = single_offset * 2;

    let last_rank = RANK_1 | RANK_8;
    let single_targets = single_push & check_mask;
    let promotions = single_targets & last_rank;

    record_pawn_moves(mv_list, single_targets & !last_rank, single_offset, QUIET);
    if promotions != 0 {
        record_promotions(mv_list, promotions, single_offset, QUIET);
    }
    record_pawn_moves(
        mv_list,
        double_push & check_mask,
        double_offset,
        DOUBLE_PUSH,
    );
}

/// Generate and record all _legal_ pawn captures.
///
/// A pawn _capture_ is any pawn move which captures a piece,
/// including those that result in promotions.
///
/// A move is considered legal if it follows all normal rules of the game _and_
/// it does not leave the king in check (i.e., it is not a pseudo-legal move).
pub fn pawn_captures<S: Side>(
    pos: &Position,
    pin_straight: BitBoard,
    pin_diag: BitBoard,
    check_mask: BitBoard,
    mv_list: &mut MoveList,
) {
    let our_pawns = pos.colors[S::US] & pos.pieces[Pawn] & !pin_straight;
    let free = our_pawns & !pin_diag;
    let pinned = our_pawns & pin_diag;
    let targets = pos.colors[S::THEM] & check_mask;

    let shift_left = |pawns: BitBoard| match S::US {
        Color::White => (pawns & !FILE_A) << 7,
        Color::Black => (pawns & !FILE_A) >> 9,
    };
    let shift_right = |pawns: BitBoard| match S::US {
        Color::White => (pawns & !FILE_H) << 9,
        Color::Black => (pawns & !FILE_H) >> 7,
    };

    let left_captures = targets & (shift_left(free) | (shift_left(pinned) & pin_diag));
    let right_captures = targets & (shift_right(free) | (shift_right(pinned) & pin_diag));

    let (left_offset, right_offset) = match S::US {
        Color::White => (7, 9),
        Color::Black => (-9, -7),
    };

    let last_rank = RANK_1 | RANK_8;
    for (captures, offset) in [(left_captures, left_offset), (right_captures, right_offset)] {
        record_pawn_moves(mv_list, captures & !last_rank, offset, CAPTURE);
        let promotions = captures & last_rank;
        if promotions != 0 {
            record_promotions(mv_list, promotions, offset, CAPTURE);
        }
    }
}

fn record_pawn_moves(list: &mut MoveList, mut targets: BitBoard, offset: i8, flags: u16) {
    while targets != 0 {
        let to = Square::new(targets.trailing_zeros() as u8);
        let from = Square::new((to as i8 - offset) as u8);
        targets &= targets - 1;
        list.push(Move::new(from, to, flags));
    }
}

#[cold]
#[inline(never)]
fn record_promotions(list: &mut MoveList, mut targets: BitBoard, offset: i8, flags: u16) {
    while targets != 0 {
        let to = Square::new(targets.trailing_zeros() as u8);
        let from = Square::new((to as i8 - offset) as u8);
        targets &= targets - 1;
        for flag in [PROMOTE_QUEEN, PROMOTE_KNIGHT, PROMOTE_BISHOP, PROMOTE_ROOK] {
            list.push(Move::new(from, to, flag | flags));
        }
    }
}
