use crate::eval::params::FILE_MASKS;
use chess::{
    get_bishop_moves, get_knight_moves, get_rook_moves, BitBoard, Board, Color, Piece, Rank,
};

/// Evaluates rooks on open files, semi-open files, and 7th rank intrusion
pub fn evaluate_rooks(board: &Board, color: Color, our_pawns: u64, enemy_pawns: u64) -> i32 {
    let mut bonus = 0;
    let our_rooks = board.pieces(Piece::Rook) & board.color_combined(color);
    let seventh_rank = match color {
        Color::White => Rank::Seventh,
        Color::Black => Rank::Second,
    };
    let enemy_color = !color;
    let enemy_king_rank = (board.pieces(Piece::King) & board.color_combined(enemy_color))
        .into_iter()
        .next()
        .map(|sq| sq.get_rank());

    for sq in our_rooks {
        let f = sq.get_file().to_index();
        let mask = FILE_MASKS[f];
        let has_our_pawn = (our_pawns & mask) != 0;
        let has_enemy_pawn = (enemy_pawns & mask) != 0;

        if !has_our_pawn && !has_enemy_pawn {
            bonus += 35; // Fully open file
        } else if !has_our_pawn && has_enemy_pawn {
            bonus += 20; // Semi-open file targeting enemy pawn
        }

        // Rook on 7th rank ("Pig on the 7th")
        if sq.get_rank() == seventh_rank {
            let enemy_pawns_on_7th = (board.pieces(Piece::Pawn) & board.color_combined(enemy_color))
                .into_iter()
                .any(|p| p.get_rank() == seventh_rank);
            let enemy_king_trapped = enemy_king_rank == Some(seventh_rank)
                || enemy_king_rank == Some(match color {
                    Color::White => Rank::Eighth,
                    Color::Black => Rank::First,
                });

            if enemy_pawns_on_7th || enemy_king_trapped {
                bonus += 40; // Devastating 7th-rank rook
            } else {
                bonus += 20;
            }
        }
    }
    bonus
}

/// Evaluates opening minor piece development and premature queen excursions
pub fn evaluate_development(board: &Board, color: Color, total_pieces: i32) -> i32 {
    if total_pieces < 26 {
        return 0; // Development terms only apply in opening
    }

    let mut penalty = 0;
    let back_rank = match color {
        Color::White => Rank::First,
        Color::Black => Rank::Eighth,
    };

    let our_pieces = board.color_combined(color);
    let undeveloped_knights = board.pieces(Piece::Knight) & our_pieces;
    for sq in undeveloped_knights {
        if sq.get_rank() == back_rank {
            penalty += 15; // Undeveloped knight
        }
    }

    let undeveloped_bishops = board.pieces(Piece::Bishop) & our_pieces;
    for sq in undeveloped_bishops {
        if sq.get_rank() == back_rank {
            penalty += 15; // Undeveloped bishop
        }
    }

    // Queen moved too early while minors are still sleeping on back rank
    let our_queens = board.pieces(Piece::Queen) & our_pieces;
    for sq in our_queens {
        if sq.get_rank() != back_rank {
            let minors_on_back = (board.pieces(Piece::Knight) | board.pieces(Piece::Bishop))
                & our_pieces;
            let minors_back_count = minors_on_back
                .into_iter()
                .filter(|s| s.get_rank() == back_rank)
                .count();
            if minors_back_count >= 2 {
                penalty += 30; // Premature queen sortie
            }
        }
    }

    penalty
}

/// Evaluates safe mobility, knight outposts, and bad bishop penalties
pub fn evaluate_mobility_and_outposts(
    board: &Board,
    color: Color,
    safe_squares: BitBoard,
    our_pawn_attacks: BitBoard,
) -> i32 {
    let mut score = 0;
    let our_pieces = board.color_combined(color);
    let occupied = *board.combined();
    let our_pawns = board.pieces(Piece::Pawn) & our_pieces;

    // Knights: safe mobility + central outposts
    let knights = board.pieces(Piece::Knight) & our_pieces;
    for sq in knights {
        let moves = get_knight_moves(sq) & safe_squares & !our_pieces;
        score += (moves.popcnt() as i32) * 4;

        let file = sq.get_file().to_index();
        let rank = sq.get_rank().to_index();
        let is_central_file = file >= 2 && file <= 5;
        let is_advanced_rank = match color {
            Color::White => (3..=5).contains(&rank),
            Color::Black => (2..=4).contains(&rank),
        };

        if is_central_file
            && is_advanced_rank
            && (BitBoard::from_square(sq) & our_pawn_attacks).0 != 0
        {
            score += 25; // Protected knight outpost
        } else if file == 0 || file == 7 {
            score -= 12; // Knight on the rim is dim
        }
    }

    // Light square mask: (rank + file) % 2 != 0
    const LIGHT_SQUARES: u64 = 0x55AA55AA55AA55AA;

    // Bishops: safe diagonal moves + bad bishop penalty
    let bishops = board.pieces(Piece::Bishop) & our_pieces;
    for sq in bishops {
        let moves = get_bishop_moves(sq, occupied) & safe_squares & !our_pieces;
        score += (moves.popcnt() as i32) * 4;

        // Bad bishop detection: bishop blocked by its own central pawns on the same color
        let is_light_bishop = (LIGHT_SQUARES & (1u64 << sq.to_index())) != 0;
        let central_pawns = our_pawns.into_iter().filter(|p_sq| {
            let f = p_sq.get_file().to_index();
            let r = p_sq.get_rank().to_index();
            f >= 2 && f <= 5 && r >= 2 && r <= 5
        });

        let same_color_central_pawns = central_pawns
            .filter(|p_sq| {
                let is_light_pawn = (LIGHT_SQUARES & (1u64 << p_sq.to_index())) != 0;
                is_light_pawn == is_light_bishop
            })
            .count();

        if same_color_central_pawns >= 3 {
            score -= (same_color_central_pawns as i32) * 12; // Severely restricted "tall pawn" bishop
        }
    }

    // Rooks: safe orthogonal moves + penalty for trapped rook on back rank
    let back_rank = match color {
        Color::White => Rank::First,
        Color::Black => Rank::Eighth,
    };
    let rooks = board.pieces(Piece::Rook) & our_pieces;
    for sq in rooks {
        let moves = get_rook_moves(sq, occupied) & safe_squares & !our_pieces;
        let mob = moves.popcnt() as i32;
        score += mob * 2;
        if sq.get_rank() == back_rank && mob <= 2 {
            score -= 20; // Trapped/undeveloped rook
        }
    }

    // Queens: safe mobility (prevents passive queen or undervaluing Q vs R+B)
    let queens = board.pieces(Piece::Queen) & our_pieces;
    for sq in queens {
        let moves = (get_bishop_moves(sq, occupied) | get_rook_moves(sq, occupied))
            & safe_squares
            & !our_pieces;
        score += (moves.popcnt() as i32) * 2;
    }

    score
}
