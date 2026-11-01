use chess::{Board, Color, Piece, Square};
use std::sync::OnceLock;

static PASSED_MASKS: OnceLock<[[u64; 64]; 2]> = OnceLock::new();

fn init_passed_masks() -> [[u64; 64]; 2] {
    let mut masks = [[0u64; 64]; 2];

    for sq in 0..64 {
        let f = sq % 8;
        let r = sq / 8;

        let mut white_mask = 0u64;
        let mut black_mask = 0u64;

        for nr in (r + 1)..8 {
            white_mask |= 1u64 << (nr * 8 + f);
            if f > 0 {
                white_mask |= 1u64 << (nr * 8 + f - 1);
            }
            if f < 7 {
                white_mask |= 1u64 << (nr * 8 + f + 1);
            }
        }

        for nr in 0..r {
            black_mask |= 1u64 << (nr * 8 + f);
            if f > 0 {
                black_mask |= 1u64 << (nr * 8 + f - 1);
            }
            if f < 7 {
                black_mask |= 1u64 << (nr * 8 + f + 1);
            }
        }

        masks[0][sq] = white_mask;
        masks[1][sq] = black_mask;
    }

    masks
}

#[inline]
pub fn is_passed_pawn(square_idx: usize, color: Color, enemy_pawns: u64) -> bool {
    let masks = PASSED_MASKS.get_or_init(init_passed_masks);
    let color_idx = match color {
        Color::White => 0,
        Color::Black => 1,
    };
    (enemy_pawns & masks[color_idx][square_idx]) == 0
}

/// Tapered passed pawn bonus: significantly higher in endgame where passed pawns win games.
#[inline]
pub fn passed_pawn_bonus(rank_idx: usize, color: Color, phase: i32) -> i32 {
    let relative_rank = match color {
        Color::White => rank_idx,
        Color::Black => 7 - rank_idx,
    };

    const MG_PASSED: [i32; 8] = [0, 10, 20, 35, 60, 100, 160, 0];
    const EG_PASSED: [i32; 8] = [0, 15, 30, 55, 95, 150, 230, 0];

    let mg = MG_PASSED[relative_rank];
    let eg = EG_PASSED[relative_rank];
    (mg * phase + eg * (24 - phase)) / 24
}

#[inline]
pub fn is_connected_passed_pawn(square: Square, color: Color, our_pawns: u64) -> bool {
    let rank = square.get_rank();
    let file = square.get_file();

    let adj_ranks = match color {
        Color::White => [rank, if rank.to_index() > 0 { rank.down() } else { rank }],
        Color::Black => [rank, if rank.to_index() < 7 { rank.up() } else { rank }],
    };

    let adj_files = [
        if file.to_index() > 0 { Some(file.left()) } else { None },
        if file.to_index() < 7 { Some(file.right()) } else { None },
    ];

    for r in adj_ranks {
        for f in adj_files.into_iter().flatten() {
            let neighbor_sq = Square::make_square(r, f);
            if (our_pawns & (1u64 << neighbor_sq.to_index())) != 0 {
                return true;
            }
        }
    }

    false
}

/// Evaluates doubled and isolated pawn defects
pub fn evaluate_pawn_structure(board: &Board, color: Color) -> i32 {
    let our_pawns = board.pieces(Piece::Pawn) & board.color_combined(color);
    let mut penalty = 0;

    let mut file_counts = [0i32; 8];
    for sq in our_pawns {
        file_counts[sq.get_file().to_index()] += 1;
    }

    for f in 0..8 {
        // Doubled pawn penalty (-25 cp per extra pawn on same file)
        if file_counts[f] > 1 {
            penalty += (file_counts[f] - 1) * 25;
        }

        // Isolated pawn penalty (-20 cp if no friendly pawns on adjacent files)
        if file_counts[f] > 0 {
            let left_has = if f > 0 { file_counts[f - 1] > 0 } else { false };
            let right_has = if f < 7 { file_counts[f + 1] > 0 } else { false };
            if !left_has && !right_has {
                penalty += 20 * file_counts[f];
            }
        }
    }

    penalty
}
