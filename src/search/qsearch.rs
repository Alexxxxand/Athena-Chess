use crate::eval;
use crate::search::negamax::Searcher;
use crate::search::order::{is_capture, order_moves};
use crate::see;
use chess::{Board, MoveGen};

pub fn quiescence(searcher: &mut Searcher, board: &Board, mut alpha: i32, beta: i32) -> i32 {
    searcher.nodes += 1;

    if searcher.should_stop() {
        return 0;
    }

    let stand_pat = eval::evaluate(board);

    if stand_pat >= beta {
        return beta;
    }

    if stand_pat > alpha {
        alpha = stand_pat;
    }

    // Delta pruning: if stand_pat + queen value cannot raise alpha, skip unless high danger
    let big_delta = eval::QUEEN_VALUE + 200;
    if stand_pat < alpha - big_delta {
        return alpha;
    }

    let mut captures: Vec<chess::ChessMove> = MoveGen::new_legal(board)
        .filter(|m| is_capture(board, m) || m.get_promotion().is_some())
        .collect();

    if captures.is_empty() {
        return stand_pat;
    }

    order_moves(board, &mut captures, None, &[None, None], &searcher.history);

    for mv in captures {
        // SEE pruning: prune captures that lose material even in quiescence
        if !see::see_ge(board, &mv, 0) {
            continue;
        }

        let new_board = board.make_move_new(mv);
        let score = -quiescence(searcher, &new_board, -beta, -alpha);

        if searcher.stop_signal.load(std::sync::atomic::Ordering::Relaxed) {
            return 0;
        }

        if score >= beta {
            return beta;
        }

        if score > alpha {
            alpha = score;
        }
    }

    alpha
}
