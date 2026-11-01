pub mod king;
pub mod params;
pub mod pawns;
pub mod pieces;

pub use params::*;

use chess::{BitBoard, Board, Color, File, Piece, Rank, Square};

/// Main static evaluation function.
/// Positive score favors side to move.
pub fn evaluate(board: &Board) -> i32 {
    let mut white_score = 0;
    let mut black_score = 0;
    let mut white_material = 0;
    let mut black_material = 0;
    let mut total_pieces = 0;

    let mut white_king_sq = Square::make_square(Rank::First, File::E);
    let mut black_king_sq = Square::make_square(Rank::Eighth, File::E);

    let white_pawns = (board.pieces(Piece::Pawn) & board.color_combined(Color::White)).0;
    let black_pawns = (board.pieces(Piece::Pawn) & board.color_combined(Color::Black)).0;

    // Calculate game phase from non-pawn material (24 = full middlegame, 0 = pure pawn endgame)
    let knights = board.pieces(Piece::Knight).popcnt() as i32;
    let bishops = board.pieces(Piece::Bishop).popcnt() as i32;
    let rooks = board.pieces(Piece::Rook).popcnt() as i32;
    let queens = board.pieces(Piece::Queen).popcnt() as i32;
    let phase = ((knights * 1) + (bishops * 1) + (rooks * 2) + (queens * 4)).min(24);

    for square_idx in 0..64 {
        let square = unsafe { Square::new(square_idx as u8) };

        if let Some(piece) = board.piece_on(square) {
            total_pieces += 1;
            match board.color_on(square) {
                Some(Color::White) => {
                    let val = piece_value(piece);
                    white_score += val;

                    if piece != Piece::King {
                        white_material += val;
                        white_score += pst_value(piece, square_idx);
                    } else {
                        white_score += king_pst(square_idx, phase);
                        white_king_sq = square;
                    }

                    if piece == Piece::Pawn
                        && pawns::is_passed_pawn(square_idx, Color::White, black_pawns)
                    {
                        let mut bonus =
                            pawns::passed_pawn_bonus(square.get_rank().to_index(), Color::White, phase);
                        if pawns::is_connected_passed_pawn(square, Color::White, white_pawns) {
                            bonus += 35;
                        }
                        white_score += bonus;
                    }
                }
                Some(Color::Black) => {
                    let val = piece_value(piece);
                    black_score += val;
                    let flipped_idx = square_idx ^ 56;

                    if piece != Piece::King {
                        black_material += val;
                        black_score += pst_value(piece, flipped_idx);
                    } else {
                        black_score += king_pst(flipped_idx, phase);
                        black_king_sq = square;
                    }

                    if piece == Piece::Pawn
                        && pawns::is_passed_pawn(square_idx, Color::Black, white_pawns)
                    {
                        let mut bonus =
                            pawns::passed_pawn_bonus(square.get_rank().to_index(), Color::Black, phase);
                        if pawns::is_connected_passed_pawn(square, Color::Black, black_pawns) {
                            bonus += 35;
                        }
                        black_score += bonus;
                    }
                }
                None => {}
            }
        }
    }

    // Bishop pair bonus (+50 cp)
    let white_bishops =
        (board.pieces(Piece::Bishop) & board.color_combined(Color::White)).popcnt();
    if white_bishops >= 2 {
        white_score += 50;
    }
    let black_bishops =
        (board.pieces(Piece::Bishop) & board.color_combined(Color::Black)).popcnt();
    if black_bishops >= 2 {
        black_score += 50;
    }

    // Penalty for blocking d2/e2 or d7/e7 central pawns with bishops
    let d3 = Square::make_square(Rank::Third, File::D);
    let d2 = Square::make_square(Rank::Second, File::D);
    if board.piece_on(d3) == Some(Piece::Bishop)
        && board.color_on(d3) == Some(Color::White)
        && board.piece_on(d2) == Some(Piece::Pawn)
        && board.color_on(d2) == Some(Color::White)
    {
        white_score -= 40;
    }

    let e3 = Square::make_square(Rank::Third, File::E);
    let e2 = Square::make_square(Rank::Second, File::E);
    if board.piece_on(e3) == Some(Piece::Bishop)
        && board.color_on(e3) == Some(Color::White)
        && board.piece_on(e2) == Some(Piece::Pawn)
        && board.color_on(e2) == Some(Color::White)
    {
        white_score -= 40;
    }

    let d6 = Square::make_square(Rank::Sixth, File::D);
    let d7 = Square::make_square(Rank::Seventh, File::D);
    if board.piece_on(d6) == Some(Piece::Bishop)
        && board.color_on(d6) == Some(Color::Black)
        && board.piece_on(d7) == Some(Piece::Pawn)
        && board.color_on(d7) == Some(Color::Black)
    {
        black_score -= 40;
    }

    let e6 = Square::make_square(Rank::Sixth, File::E);
    let e7 = Square::make_square(Rank::Seventh, File::E);
    if board.piece_on(e6) == Some(Piece::Bishop)
        && board.color_on(e6) == Some(Color::Black)
        && board.piece_on(e7) == Some(Piece::Pawn)
        && board.color_on(e7) == Some(Color::Black)
    {
        black_score -= 40;
    }

    // 1. King safety and pawn shield (scaled by game phase)
    let white_safety = king::evaluate_king_safety(board, white_king_sq, Color::White);
    let black_safety = king::evaluate_king_safety(board, black_king_sq, Color::Black);
    white_score += (white_safety * phase) / 24;
    black_score += (black_safety * phase) / 24;

    // 2. Open and semi-open files for rooks + 7th rank intrusion
    white_score += pieces::evaluate_rooks(board, Color::White, white_pawns, black_pawns);
    black_score += pieces::evaluate_rooks(board, Color::Black, black_pawns, white_pawns);

    // 3. Doubled and isolated pawn penalties
    white_score -= pawns::evaluate_pawn_structure(board, Color::White);
    black_score -= pawns::evaluate_pawn_structure(board, Color::Black);

    // 4. Opening development harmony
    white_score -= pieces::evaluate_development(board, Color::White, total_pieces);
    black_score -= pieces::evaluate_development(board, Color::Black, total_pieces);

    // 5. Endgame mating king-drive
    if white_material > black_material {
        white_score += king::evaluate_mating_endgame(
            white_king_sq,
            black_king_sq,
            white_material,
            black_material,
        );
    } else if black_material > white_material {
        black_score += king::evaluate_mating_endgame(
            black_king_sq,
            white_king_sq,
            black_material,
            white_material,
        );
    }

    // 6. Piece mobility, knight outposts, and bad bishop penalties
    let not_a_file = 0xfefefefefefefefe;
    let not_h_file = 0x7f7f7f7f7f7f7f7f;
    let white_pawn_attacks = BitBoard(
        ((white_pawns & not_a_file) << 7) | ((white_pawns & not_h_file) << 9),
    );
    let black_pawn_attacks = BitBoard(
        ((black_pawns & not_h_file) >> 7) | ((black_pawns & not_a_file) >> 9),
    );

    let white_safe_squares = !black_pawn_attacks;
    let black_safe_squares = !white_pawn_attacks;

    white_score += pieces::evaluate_mobility_and_outposts(
        board,
        Color::White,
        white_safe_squares,
        white_pawn_attacks,
    );
    black_score += pieces::evaluate_mobility_and_outposts(
        board,
        Color::Black,
        black_safe_squares,
        black_pawn_attacks,
    );

    let score = white_score - black_score;

    match board.side_to_move() {
        Color::White => score,
        Color::Black => -score,
    }
}
