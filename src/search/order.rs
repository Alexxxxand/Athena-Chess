use crate::eval;
use crate::see;
use chess::{Board, ChessMove, Piece};

#[inline]
pub fn is_capture(board: &Board, mv: &ChessMove) -> bool {
    board.piece_on(mv.get_dest()).is_some()
        || (board.piece_on(mv.get_source()) == Some(Piece::Pawn)
            && mv.get_source().get_file() != mv.get_dest().get_file())
}

#[inline]
pub fn is_tactical(board: &Board, mv: &ChessMove) -> bool {
    is_capture(board, mv) || mv.get_promotion().is_some()
}

pub fn score_move(
    board: &Board,
    mv: &ChessMove,
    tt_move: Option<ChessMove>,
    killers: &[Option<ChessMove>; 2],
    history: &[[[i32; 64]; 64]; 2],
) -> i32 {
    // 1. Transposition table move gets absolute top priority
    if Some(*mv) == tt_move {
        return 100_000;
    }

    // 2. Promotions
    if let Some(prom) = mv.get_promotion() {
        return 90_000 + eval::piece_value(prom);
    }

    // 3. Captures scored by SEE (Static Exchange Evaluation)
    if is_capture(board, mv) {
        let see_score = see::see(board, mv);
        if see_score > 0 {
            return 50_000 + see_score; // Winning capture
        } else if see_score == 0 {
            return 40_000; // Equal trade
        } else {
            return -10_000 + see_score; // Losing capture
        }
    }

    // 4. Killer quiet moves (caused beta-cutoff at this ply)
    if Some(*mv) == killers[0] {
        return 30_000;
    }
    if Some(*mv) == killers[1] {
        return 25_000;
    }

    // 5. History heuristic
    let c = match board.side_to_move() {
        chess::Color::White => 0,
        chess::Color::Black => 1,
    };
    let src = mv.get_source().to_index();
    let dst = mv.get_dest().to_index();
    let h = history[c][src][dst];

    h.min(20_000)
}

pub fn order_moves(
    board: &Board,
    moves: &mut [ChessMove],
    tt_move: Option<ChessMove>,
    killers: &[Option<ChessMove>; 2],
    history: &[[[i32; 64]; 64]; 2],
) {
    let mut scores: Vec<(ChessMove, i32)> = moves
        .iter()
        .map(|&m| (m, score_move(board, &m, tt_move, killers, history)))
        .collect();

    scores.sort_unstable_by(|a, b| b.1.cmp(&a.1));

    for (i, (m, _)) in scores.into_iter().enumerate() {
        moves[i] = m;
    }
}
