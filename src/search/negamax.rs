use crate::eval;
use crate::search::order::{is_tactical, order_moves};
use crate::search::qsearch::quiescence;
use crate::search::tt::{TTEntry, TTFlag, TT_MASK};
use chess::{Board, BoardStatus, ChessMove, Color, MoveGen, Piece};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub struct Searcher {
    pub stop_signal: Arc<AtomicBool>,
    pub start_time: Instant,
    pub time_budget: Option<Duration>,
    pub nodes: u64,
    pub tt: Vec<Option<TTEntry>>,
    pub killers: [[Option<ChessMove>; 2]; 64],
    pub history: [[[i32; 64]; 64]; 2],
    pub root_color: Color,
    pub pos_history: Vec<u64>,
}

impl Searcher {
    pub fn new(
        stop_signal: Arc<AtomicBool>,
        time_budget: Option<Duration>,
        game_history: &[u64],
        root_color: Color,
        tt: Vec<Option<TTEntry>>,
    ) -> Self {
        let mut pos_history = Vec::with_capacity(game_history.len() + 64);
        pos_history.extend_from_slice(game_history);

        Self {
            stop_signal,
            start_time: Instant::now(),
            time_budget,
            nodes: 0,
            tt,
            killers: [[None; 2]; 64],
            history: [[[0; 64]; 64]; 2],
            root_color,
            pos_history,
        }
    }

    #[inline]
    pub fn should_stop(&self) -> bool {
        if self.stop_signal.load(Ordering::Relaxed) {
            return true;
        }
        if self.nodes % 2048 == 0 {
            if let Some(budget) = self.time_budget {
                if self.start_time.elapsed() >= budget {
                    self.stop_signal.store(true, Ordering::Relaxed);
                    return true;
                }
            }
        }
        false
    }

    /// Checks for threefold repetition and cycles in the search tree.
    #[inline]
    pub fn is_repetition(&self, hash: u64, ply: i32) -> bool {
        if ply == 0 || self.pos_history.len() < 2 {
            return false;
        }

        let curr_idx = self.pos_history.len() - 1;
        let root_idx = curr_idx.saturating_sub(ply as usize);

        let mut i = curr_idx;
        let mut count = 0;

        // Positions can only repeat on the same side to move (step 2 plies).
        while i >= 2 {
            i -= 2;
            if self.pos_history[i] == hash {
                count += 1;
                // Cycle within the current search branch
                if i > root_idx {
                    return true;
                }
                // Repetition from game history
                if count >= 1 {
                    return true;
                }
            }
        }

        false
    }

    /// Evaluates draws with a contempt factor.
    /// From the root perspective, draws are penalized with -15 cp so the engine
    /// prefers playing for a win unless the position is worse than -15 cp.
    #[inline]
    pub fn draw_score(&self, board: &Board) -> i32 {
        const CONTEMPT: i32 = 15;
        if board.side_to_move() == self.root_color {
            -CONTEMPT
        } else {
            CONTEMPT
        }
    }
}

#[inline]
fn has_non_pawn_material(board: &Board) -> bool {
    let side = board.side_to_move();
    let our_pieces = board.color_combined(side);
    let non_pawns_kings = board.pieces(Piece::Knight)
        | board.pieces(Piece::Bishop)
        | board.pieces(Piece::Rook)
        | board.pieces(Piece::Queen);
    (non_pawns_kings & our_pieces).popcnt() > 0
}

pub fn negamax(
    searcher: &mut Searcher,
    board: &Board,
    depth: i32,
    ply: i32,
    mut alpha: i32,
    beta: i32,
    allow_null: bool,
) -> i32 {
    searcher.nodes += 1;

    if searcher.should_stop() {
        return 0;
    }

    if ply > 0 && searcher.is_repetition(board.get_hash(), ply) {
        return searcher.draw_score(board);
    }

    match board.status() {
        BoardStatus::Checkmate => return -30000 + ply,
        BoardStatus::Stalemate => return searcher.draw_score(board),
        BoardStatus::Ongoing => {}
    }

    let in_check = board.checkers().popcnt() > 0;
    let extension = if in_check && ply < 24 { 1 } else { 0 };

    if depth <= 0 && extension == 0 {
        return quiescence(searcher, board, alpha, beta);
    }

    let static_eval = if !in_check {
        Some(eval::evaluate(board))
    } else {
        None
    };

    // --- Reverse Futility Pruning (RFP / Static Null Move Pruning) ---
    if allow_null && !in_check && depth <= 2 && ply > 0 && beta.abs() < 25000 {
        if let Some(eval_val) = static_eval {
            let margin = 95 * depth;
            if eval_val - margin >= beta {
                return beta; // Pruned!
            }
        }
    }

    // --- Null-Move Pruning (NMP) ---
    if allow_null && !in_check && depth >= 3 && ply > 0 && has_non_pawn_material(board) {
        if let Some(null_board) = board.null_move() {
            let r = if depth >= 6 { 3 } else { 2 };
            let null_score =
                -negamax(searcher, &null_board, depth - 1 - r, ply + 1, -beta, -beta + 1, false);
            if null_score >= beta {
                return beta; // Pruned!
            }
        }
    }

    // --- Transposition Table probe ---
    let hash = board.get_hash();
    let tt_index = (hash as usize) & TT_MASK;
    let mut tt_move = None;

    if let Some(entry) = &searcher.tt[tt_index] {
        if entry.key == hash {
            tt_move = entry.best_move;

            if entry.depth >= depth as i8 && ply > 0 {
                let mut score = entry.score;
                if score > 20000 {
                    score -= ply;
                } else if score < -20000 {
                    score += ply;
                }

                match entry.flag {
                    TTFlag::Exact => return score,
                    TTFlag::LowerBound => {
                        if score >= beta {
                            return beta;
                        }
                    }
                    TTFlag::UpperBound => {
                        if score <= alpha {
                            return alpha;
                        }
                    }
                }
            }
        }
    }

    let mut moves: Vec<ChessMove> = MoveGen::new_legal(board).collect();
    if moves.is_empty() {
        return if in_check {
            -30000 + ply
        } else {
            searcher.draw_score(board)
        };
    }

    let alpha_orig = alpha;
    let current_killers = if (ply as usize) < 64 {
        searcher.killers[ply as usize]
    } else {
        [None, None]
    };

    order_moves(board, &mut moves, tt_move, &current_killers, &searcher.history);

    let mut best_move_node = None;
    let mut best_score = -50000;
    let mut moves_searched = 0;

    for mv in moves {
        moves_searched += 1;
        let new_board = board.make_move_new(mv);
        let is_tactical_move = is_tactical(board, &mv);
        let gives_check = new_board.checkers().popcnt() > 0;

        // --- Futility Pruning (FP) at frontier depth ---
        if depth == 1
            && moves_searched > 1
            && !in_check
            && !is_tactical_move
            && !gives_check
            && alpha.abs() < 25000
        {
            if let Some(eval_val) = static_eval {
                if eval_val + 180 <= alpha {
                    continue; // Skip quiet moves that cannot raise alpha
                }
            }
        }

        searcher.pos_history.push(new_board.get_hash());

        // --- PVS (Principal Variation Search) + Late Move Reductions (LMR) ---
        let score = if moves_searched == 1 {
            // Search PV move with full window [alpha, beta]
            -negamax(searcher, &new_board, depth - 1 + extension, ply + 1, -beta, -alpha, true)
        } else {
            // Search non-PV moves with null window [-alpha - 1, -alpha]
            let mut s = if moves_searched > 3
                && depth >= 3
                && !in_check
                && !is_tactical_move
                && !gives_check
                && current_killers[0] != Some(mv)
                && current_killers[1] != Some(mv)
            {
                // Dynamic reduction: 2 plies if deep & late move, otherwise 1 ply
                let reduction = if depth >= 6 && moves_searched > 6 { 2 } else { 1 };
                let red_depth = (depth - 1 - reduction + extension).max(1);

                let red =
                    -negamax(searcher, &new_board, red_depth, ply + 1, -alpha - 1, -alpha, true);
                if red > alpha {
                    // Re-search at full depth with null window if reduced search failed high
                    -negamax(
                        searcher,
                        &new_board,
                        depth - 1 + extension,
                        ply + 1,
                        -alpha - 1,
                        -alpha,
                        true,
                    )
                } else {
                    red
                }
            } else {
                -negamax(
                    searcher,
                    &new_board,
                    depth - 1 + extension,
                    ply + 1,
                    -alpha - 1,
                    -alpha,
                    true,
                )
            };

            // Re-search with full window if score exceeds alpha
            if s > alpha && s < beta {
                s = -negamax(searcher, &new_board, depth - 1 + extension, ply + 1, -beta, -alpha, true);
            }
            s
        };

        searcher.pos_history.pop();

        if searcher.stop_signal.load(Ordering::Relaxed) {
            return 0;
        }

        if score > best_score {
            best_score = score;
            best_move_node = Some(mv);
        }

        if score > alpha {
            alpha = score;
        }

        if score >= beta {
            // Beta-cutoff: store quiet killer move and update history heuristic
            if !is_tactical(board, &mv) {
                if (ply as usize) < 64 {
                    if searcher.killers[ply as usize][0] != Some(mv) {
                        searcher.killers[ply as usize][1] = searcher.killers[ply as usize][0];
                        searcher.killers[ply as usize][0] = Some(mv);
                    }
                }
                let c = match board.side_to_move() {
                    chess::Color::White => 0,
                    chess::Color::Black => 1,
                };
                let src = mv.get_source().to_index();
                let dst = mv.get_dest().to_index();
                searcher.history[c][src][dst] += depth * depth;
            }
            break;
        }
    }

    // --- Transposition Table storage with depth-preferred replacement ---
    if !searcher.stop_signal.load(Ordering::Relaxed) {
        let flag = if best_score >= beta {
            TTFlag::LowerBound
        } else if best_score > alpha_orig {
            TTFlag::Exact
        } else {
            TTFlag::UpperBound
        };

        let mut stored_score = best_score;
        if stored_score > 20000 {
            stored_score += ply;
        } else if stored_score < -20000 {
            stored_score -= ply;
        }

        let best_move_to_store = best_move_node.or_else(|| {
            if let Some(existing) = &searcher.tt[tt_index] {
                if existing.key == hash {
                    return existing.best_move;
                }
            }
            None
        });

        let should_replace = match &searcher.tt[tt_index] {
            None => true,
            Some(existing) => existing.key != hash || (depth as i8) >= existing.depth,
        };

        if should_replace {
            searcher.tt[tt_index] = Some(TTEntry {
                key: hash,
                depth: depth as i8,
                score: stored_score,
                flag,
                best_move: best_move_to_store,
            });
        }
    }

    best_score
}
