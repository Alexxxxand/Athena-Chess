pub mod negamax;
pub mod order;
pub mod qsearch;
pub mod tt;

pub use negamax::{negamax, Searcher};
pub use order::order_moves;
pub use tt::{TTEntry, TT_SIZE};

use chess::{Board, ChessMove, MoveGen};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, Debug)]
pub struct SearchLimits {
    pub max_depth: i32,
    pub time_budget: Option<Duration>,
}

pub fn search(
    board: &Board,
    game_history: &[u64],
    limits: SearchLimits,
    stop_signal: Arc<AtomicBool>,
    tt: Vec<Option<TTEntry>>,
) -> (ChessMove, Vec<Option<TTEntry>>) {
    let mut searcher = Searcher::new(
        stop_signal.clone(),
        limits.time_budget,
        game_history,
        board.side_to_move(),
        tt,
    );

    let mut legal_moves: Vec<ChessMove> = MoveGen::new_legal(board).collect();
    if legal_moves.is_empty() {
        panic!("Search called on terminal board state");
    }

    let mut best_move = legal_moves[0];
    order_moves(board, &mut legal_moves, None, &[None, None], &searcher.history);

    let mut prev_score: i32 = 0;

    for depth in 1..=limits.max_depth {
        let mut best_move_this_iteration = None;
        let mut best_score_this_iteration = -50000;

        let mut delta = 35;
        let mut alpha = if depth >= 4 && prev_score.abs() < 25000 {
            (prev_score - delta).max(-50000)
        } else {
            -50000
        };
        let mut beta = if depth >= 4 && prev_score.abs() < 25000 {
            (prev_score + delta).min(50000)
        } else {
            50000
        };

        loop {
            let alpha_orig = alpha;
            let beta_orig = beta;

            let mut root_moves_searched = 0;
            let mut current_best_score = -50000;
            let mut current_best_move = None;

            for &mv in &legal_moves {
                root_moves_searched += 1;
                let new_board = board.make_move_new(mv);
                searcher.pos_history.push(new_board.get_hash());

                let score = if root_moves_searched == 1 {
                    -negamax(&mut searcher, &new_board, depth - 1, 1, -beta, -alpha, true)
                } else {
                    let mut s = -negamax(
                        &mut searcher,
                        &new_board,
                        depth - 1,
                        1,
                        -alpha - 1,
                        -alpha,
                        true,
                    );
                    if s > alpha && s < beta {
                        s = -negamax(&mut searcher, &new_board, depth - 1, 1, -beta, -alpha, true);
                    }
                    s
                };

                searcher.pos_history.pop();

                if stop_signal.load(Ordering::Relaxed) {
                    break;
                }

                if score > current_best_score {
                    current_best_score = score;
                    current_best_move = Some(mv);
                }

                if score > alpha {
                    alpha = score;
                }

                if score >= beta {
                    break;
                }
            }

            if stop_signal.load(Ordering::Relaxed) {
                break;
            }

            if current_best_score <= alpha_orig && alpha_orig > -50000 {
                alpha = (alpha - delta).max(-50000);
                delta += delta / 2;
                continue;
            } else if current_best_score >= beta_orig && beta_orig < 50000 {
                beta = (beta + delta).min(50000);
                delta += delta / 2;
                continue;
            } else {
                best_score_this_iteration = current_best_score;
                best_move_this_iteration = current_best_move;
                break;
            }
        }

        if !stop_signal.load(Ordering::Relaxed) {
            if let Some(mv) = best_move_this_iteration {
                best_move = mv;
                prev_score = best_score_this_iteration;

                let elapsed = searcher.start_time.elapsed();
                let elapsed_ms = elapsed.as_millis().max(1);
                let nps = (searcher.nodes as u128 * 1000) / elapsed_ms;

                println!(
                    "info depth {} score cp {} nodes {} time {} nps {} pv {}",
                    depth, best_score_this_iteration, searcher.nodes, elapsed_ms, nps, best_move
                );

                if let Some(pos) = legal_moves.iter().position(|&m| m == best_move) {
                    legal_moves.swap(0, pos);
                }

                if best_score_this_iteration >= 25000 || best_score_this_iteration <= -25000 {
                    break;
                }
            }
        } else {
            break;
        }

        if let Some(budget) = limits.time_budget {
            if searcher.start_time.elapsed() >= (budget * 65) / 100 {
                break;
            }
        }
    }

    (best_move, searcher.tt)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::str::FromStr;

    #[test]
    fn test_startpos_search() {
        let board = Board::default();
        let limits = SearchLimits {
            max_depth: 3,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (mv, _) = search(&board, &[board.get_hash()], limits, stop_signal, vec![None; TT_SIZE]);
        let legal_moves: Vec<ChessMove> = MoveGen::new_legal(&board).collect();
        assert!(legal_moves.contains(&mv));
    }

    #[test]
    fn test_mate_in_one() {
        let board = Board::from_str("r1bqkb1r/pppp1ppp/2n5/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 0 1").unwrap();
        let limits = SearchLimits {
            max_depth: 2,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (mv, _) = search(&board, &[board.get_hash()], limits, stop_signal, vec![None; TT_SIZE]);
        assert_eq!(mv, ChessMove::from_str("h5f7").unwrap());
    }

    #[test]
    fn test_stop_dangerous_passed_pawn() {
        let board = Board::from_str("8/4k3/8/2r5/8/2R5/3p4/4K3 w - - 0 1").unwrap();
        let limits = SearchLimits {
            max_depth: 4,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (mv, _) = search(&board, &[board.get_hash()], limits, stop_signal, vec![None; TT_SIZE]);
        assert_ne!(mv, ChessMove::from_str("c3c5").unwrap());
    }

    #[test]
    fn test_queen_sacrifice_mate_in_two() {
        let board = Board::from_str("r1b2rk1/1pp2ppp/p7/4R3/2B5/5Q2/PPP2PPP/R1B3K1 w - - 0 1").unwrap();
        let limits = SearchLimits {
            max_depth: 4,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (mv, _) = search(&board, &[board.get_hash()], limits, stop_signal, vec![None; TT_SIZE]);
        assert_eq!(mv, ChessMove::from_str("f3f7").unwrap());
    }

    #[test]
    fn test_avoid_threefold_repetition_when_winning() {
        let board = Board::from_str("k7/8/2K5/8/8/8/8/1Q6 w - - 0 1").unwrap();
        let board_after_b2 = board.make_move_new(ChessMove::from_str("b1b2").unwrap());

        let game_history = vec![
            board_after_b2.get_hash(),
            board.get_hash(),
        ];

        let limits = SearchLimits {
            max_depth: 3,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (best_move, _) = search(&board, &game_history, limits, stop_signal, vec![None; TT_SIZE]);
        assert_ne!(best_move, ChessMove::from_str("b1b2").unwrap());
        assert_eq!(best_move, ChessMove::from_str("b1b7").unwrap());
    }

    #[test]
    fn test_seek_threefold_repetition_when_losing() {
        let board = Board::from_str("4Q3/6k1/8/8/8/8/qr6/7K w - - 0 1").unwrap();
        let pos_after_e5 = board.make_move_new(ChessMove::from_str("e8e5").unwrap());

        let game_history = vec![
            pos_after_e5.get_hash(),
            board.get_hash(),
            pos_after_e5.get_hash(),
            board.get_hash(),
        ];

        let limits = SearchLimits {
            max_depth: 3,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (best_move, _) = search(&board, &game_history, limits, stop_signal, vec![None; TT_SIZE]);
        assert_eq!(best_move, ChessMove::from_str("e8e5").unwrap());
    }

    #[test]
    fn test_opponent_starts_repetition_engine_refuses_draw() {
        let board = Board::from_str("7k/3R4/8/8/8/8/r7/6QK w - - 0 1").unwrap();
        let board_repeat = board.make_move_new(ChessMove::from_str("d7d1").unwrap());

        let game_history = vec![
            board_repeat.get_hash(),
            board.get_hash(),
        ];

        let limits = SearchLimits {
            max_depth: 3,
            time_budget: None,
        };
        let stop_signal = Arc::new(AtomicBool::new(false));
        let (best_move, _) = search(&board, &game_history, limits, stop_signal, vec![None; TT_SIZE]);
        assert_ne!(best_move, ChessMove::from_str("d7d1").unwrap());
        assert_eq!(best_move, ChessMove::from_str("g1g7").unwrap());
    }

    #[test]
    fn test_zobrist_hash() {
        let b1 = Board::default();
        let b2 = Board::default();
        assert_eq!(b1.get_hash(), b2.get_hash());
    }
}
