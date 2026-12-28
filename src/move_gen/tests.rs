use super::*;
use crate::color::{Black, White};
use crate::piece::PieceType::{self, Bishop, Knight, Queen, Rook};
use crate::square::Square::*;

const STRAIGHT: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const DIAGONAL: [(i32, i32); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
const KNIGHT: [(i32, i32); 8] = [
    (1, 2),
    (2, 1),
    (-1, 2),
    (-2, 1),
    (1, -2),
    (2, -1),
    (-1, -2),
    (-2, -1),
];

fn position<const W: usize, const B: usize>(
    white: [(PieceType, Square); W],
    black: [(PieceType, Square); B],
) -> Position {
    let mut pos = Position {
        pieces: [0; 6],
        colors: [0; 2],
    };
    for (piece, square) in white {
        pos.pieces[piece] |= 1 << square as u8;
        pos.colors[Color::White] |= 1 << square as u8;
    }
    for (piece, square) in black {
        pos.pieces[piece] |= 1 << square as u8;
        pos.colors[Color::Black] |= 1 << square as u8;
    }
    pos
}

fn bit_at(file: i32, rank: i32) -> BitBoard {
    if (0..8).contains(&file) && (0..8).contains(&rank) {
        1 << (rank * 8 + file)
    } else {
        0
    }
}

fn forward<S: Side>() -> i32 {
    match S::US {
        Color::White => 1,
        Color::Black => -1,
    }
}

fn king_coordinates<S: Side>(pos: &Position) -> (i32, i32) {
    let king = (pos.pieces[King] & pos.colors[S::US]).trailing_zeros() as i32;
    (king % 8, king / 8)
}

fn sliders(pos: &Position) -> [([(i32, i32); 4], BitBoard); 2] {
    [
        (STRAIGHT, pos.pieces[Rook] | pos.pieces[Queen]),
        (DIAGONAL, pos.pieces[Bishop] | pos.pieces[Queen]),
    ]
}

fn leaper_checkers<S: Side>(pos: &Position) -> BitBoard {
    let (file, rank) = king_coordinates::<S>(pos);
    let knights = KNIGHT
        .iter()
        .fold(0, |squares, (df, dr)| squares | bit_at(file + df, rank + dr));
    let pawns = bit_at(file - 1, rank + forward::<S>()) | bit_at(file + 1, rank + forward::<S>());
    pos.colors[S::THEM] & (knights & pos.pieces[Knight] | pawns & pos.pieces[Pawn])
}

fn is_in_check<S: Side>(pos: &Position) -> bool {
    let (file, rank) = king_coordinates::<S>(pos);
    for (directions, attackers) in sliders(pos) {
        for (df, dr) in directions {
            let blocker = (1..8)
                .map(|i| bit_at(file + df * i, rank + dr * i))
                .find(|square| square & !pos.empty() != 0)
                .unwrap_or(0);
            if blocker & attackers & pos.colors[S::THEM] != 0 {
                return true;
            }
        }
    }
    leaper_checkers::<S>(pos) != 0
}

fn masks<S: Side>(pos: &Position) -> (BitBoard, BitBoard, BitBoard) {
    let (file, rank) = king_coordinates::<S>(pos);
    let ours = pos.colors[S::US];
    let theirs = pos.colors[S::THEM];
    let mut pins = [0; 2];
    let mut checkers = leaper_checkers::<S>(pos);
    let mut check_mask = checkers;

    for (i, (directions, attackers)) in sliders(pos).into_iter().enumerate() {
        for (df, dr) in directions {
            let mut line = 0;
            for step in 1..8 {
                let square = bit_at(file + df * step, rank + dr * step);
                line |= square;
                if square & theirs != 0 {
                    if square & attackers != 0 {
                        match (line & ours).count_ones() {
                            0 => {
                                checkers |= square;
                                check_mask |= line;
                            }
                            1 => pins[i] |= line,
                            _ => {}
                        }
                    }
                    break;
                }
            }
        }
    }

    let check_mask = match checkers.count_ones() {
        0 => !0,
        1 => check_mask,
        _ => 0,
    };
    (pins[0], pins[1], check_mask)
}

fn after_pawn_move<S: Side>(pos: &Position, from: BitBoard, to: BitBoard) -> Position {
    let mut next = Position {
        pieces: pos.pieces.map(|piece| piece & !to),
        colors: pos.colors.map(|color| color & !to),
    };
    next.pieces[Pawn] ^= from | to;
    next.colors[S::US] ^= from | to;
    next
}

fn slow_legal_pawn_moves<S: Side>(pos: &Position) -> Vec<u16> {
    let start_rank = match S::US {
        Color::White => 1,
        Color::Black => 6,
    };
    let mut moves = vec![];

    for from in 0..64 {
        let from_bit = 1 << from;
        if pos.pieces[Pawn] & pos.colors[S::US] & from_bit == 0 {
            continue;
        }
        let (file, rank) = (from % 8, from / 8);
        let next_rank = rank + forward::<S>();

        let mut candidates = vec![];
        let one = bit_at(file, next_rank);
        let two = bit_at(file, next_rank + forward::<S>());
        if one & pos.empty() != 0 {
            candidates.push((one, QUIET));
            if rank == start_rank && two & pos.empty() != 0 {
                candidates.push((two, DOUBLE_PUSH));
            }
        }
        for side in [-1, 1] {
            let target = bit_at(file + side, next_rank);
            if target & pos.colors[S::THEM] != 0 {
                candidates.push((target, CAPTURE));
            }
        }

        for (to_bit, flags) in candidates {
            if is_in_check::<S>(&after_pawn_move::<S>(pos, from_bit, to_bit)) {
                continue;
            }
            let from = Square::new(from as u8);
            let to = Square::new(to_bit.trailing_zeros() as u8);
            if next_rank == 0 || next_rank == 7 {
                for promotion in [PROMOTE_QUEEN, PROMOTE_KNIGHT, PROMOTE_BISHOP, PROMOTE_ROOK] {
                    moves.push(Move::new(from, to, promotion | flags).0);
                }
            } else {
                moves.push(Move::new(from, to, flags).0);
            }
        }
    }

    moves.sort();
    moves
}

fn generated<S: Side>(pos: &Position) -> Vec<u16> {
    let (pin_straight, pin_diag, check_mask) = masks::<S>(pos);
    let mut list = MoveList::new();
    pawn_moves::<S>(pos, pin_straight, pin_diag, check_mask, &mut list);
    let mut moves: Vec<u16> = list.as_slice().iter().map(|mv| mv.0).collect();
    moves.sort();
    moves
}

fn expected<const N: usize>(moves: [(Square, Square, u16); N]) -> Vec<u16> {
    let mut moves = moves
        .map(|(from, to, flags)| Move::new(from, to, flags).0)
        .to_vec();
    moves.sort();
    moves
}

#[test]
fn starting_position_has_sixteen_pushes() {
    let pos = Position::default_pos();
    assert_eq!(generated::<White>(&pos).len(), 16);
    assert_eq!(generated::<Black>(&pos).len(), 16);
}

#[test]
fn moved_pawn_cannot_double_push() {
    let pos = position([(King, A1), (Pawn, E3)], [(King, A8), (Pawn, D6)]);
    assert_eq!(generated::<White>(&pos), expected([(E3, E4, QUIET)]));
    assert_eq!(generated::<Black>(&pos), expected([(D6, D5, QUIET)]));
}

#[test]
fn adjacent_blocker_stops_both_pushes() {
    let pos = position(
        [(King, A1), (Pawn, E2), (Knight, D6)],
        [(King, A8), (Pawn, D7), (Knight, E3)],
    );
    assert_eq!(generated::<White>(&pos), expected([]));
    assert_eq!(generated::<Black>(&pos), expected([]));
}

#[test]
fn distant_blocker_stops_only_double_push() {
    let pos = position(
        [(King, A1), (Pawn, E2), (Knight, D5)],
        [(King, A8), (Pawn, D7), (Knight, E4)],
    );
    assert_eq!(generated::<White>(&pos), expected([(E2, E3, QUIET)]));
    assert_eq!(generated::<Black>(&pos), expected([(D7, D6, QUIET)]));
}

#[test]
fn captures_do_not_wrap_around_the_board() {
    let pos = position(
        [(King, E1), (Pawn, A5), (Pawn, H4)],
        [(King, E8), (Knight, H5), (Knight, A6)],
    );
    assert_eq!(generated::<White>(&pos), expected([]));

    let pos = position(
        [(King, E1), (Knight, A3), (Knight, H2), (Knight, H4), (Knight, A5)],
        [(King, E8), (Pawn, A4), (Pawn, H5)],
    );
    assert_eq!(generated::<Black>(&pos), expected([]));
}

#[test]
fn promotions_by_push_and_capture() {
    let pos = position([(King, H1), (Pawn, B7)], [(King, H7), (Rook, A8)]);
    assert_eq!(
        generated::<White>(&pos),
        expected([
            (B7, B8, PROMOTE_QUEEN),
            (B7, B8, PROMOTE_KNIGHT),
            (B7, B8, PROMOTE_BISHOP),
            (B7, B8, PROMOTE_ROOK),
            (B7, A8, PROMOTE_QUEEN | CAPTURE),
            (B7, A8, PROMOTE_KNIGHT | CAPTURE),
            (B7, A8, PROMOTE_BISHOP | CAPTURE),
            (B7, A8, PROMOTE_ROOK | CAPTURE),
        ])
    );
}

#[test]
fn pawn_pinned_on_file_can_only_push() {
    let pos = position(
        [(King, E1), (Pawn, E2)],
        [(King, A8), (Rook, E8), (Bishop, D3)],
    );
    assert_eq!(
        generated::<White>(&pos),
        expected([(E2, E3, QUIET), (E2, E4, DOUBLE_PUSH)])
    );
}

#[test]
fn pawn_pinned_on_diagonal_can_only_capture_the_pinner() {
    let pos = position(
        [(King, E1), (Pawn, F2)],
        [(King, A8), (Bishop, G3), (Knight, E3)],
    );
    assert_eq!(generated::<White>(&pos), expected([(F2, G3, CAPTURE)]));
}

#[test]
fn double_push_can_block_a_check_when_single_push_cannot() {
    let pos = position([(King, A4), (Pawn, E2)], [(King, A8), (Rook, H4)]);
    assert_eq!(generated::<White>(&pos), expected([(E2, E4, DOUBLE_PUSH)]));
}

#[test]
fn double_check_leaves_no_pawn_moves() {
    let pos = position(
        [(King, E1), (Pawn, D2), (Pawn, A2)],
        [(King, A8), (Rook, E8), (Knight, F3)],
    );
    assert_eq!(generated::<White>(&pos), expected([]));
}

#[test]
fn random_positions_match_slow_generator() {
    let mut seed = 0x9E3779B97F4A7C15u64;
    let mut random = |limit: u64| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed % limit
    };

    for _ in 0..50_000 {
        let mut pos = Position {
            pieces: [0; 6],
            colors: [0; 2],
        };
        for color in 0..2 {
            let pawns = random(7);
            let others = random(5);
            for i in 0..1 + pawns + others {
                let (piece, square) = if i == 0 {
                    (King as usize, random(64))
                } else if i <= pawns {
                    (Pawn as usize, 8 + random(48))
                } else {
                    (1 + random(4) as usize, random(64))
                };
                let free = pos.empty().rotate_right(square as u32);
                let bit = (1 << free.trailing_zeros()) as BitBoard;
                let bit = bit.rotate_left(square as u32);
                if piece == Pawn as usize && bit & (RANK_1 | RANK_8) != 0 {
                    continue;
                }
                pos.pieces[piece] |= bit;
                pos.colors[color] |= bit;
            }
        }

        assert_eq!(generated::<White>(&pos), slow_legal_pawn_moves::<White>(&pos), "white: {pos:?}");
        assert_eq!(generated::<Black>(&pos), slow_legal_pawn_moves::<Black>(&pos), "black: {pos:?}");
    }
}
