use chess::{Board, ChessMove};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;

static BOOK: OnceLock<HashMap<&'static str, &'static [&'static str]>> = OnceLock::new();

fn init_book() -> HashMap<&'static str, &'static [&'static str]> {
    let mut m = HashMap::new();

    // Startpos
    m.insert(
        "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -",
        &["e2e4", "d2d4", "g1f3", "c2c4"][..],
    );

    // e4
    m.insert(
        "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq -",
        &["e7e5", "c7c5", "e7e6", "c7c6"][..],
    );

    // e4 e5
    m.insert(
        "rnbqkbnr/pppp1ppp/8/4p3/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -",
        &["g1f3", "b1c3", "f1c4"][..],
    );

    // e4 e5 Nf3
    m.insert(
        "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -",
        &["b8c6", "g8f6"][..],
    );

    // e4 e5 Nf3 Nc6
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -",
        &["f1c4", "f1b5", "d2d4"][..],
    );

    // e4 e5 Nf3 Nc6 Bc4
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R b KQkq -",
        &["f8c5", "g8f6"][..],
    );

    // e4 e5 Nf3 Nc6 Bc4 Bc5
    m.insert(
        "r1bqk1nr/pppp1ppp/2n5/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq -",
        &["c2c3", "d2d3", "e1g1"][..],
    );

    // e4 e5 Nf3 Nc6 Bc4 Nf6
    m.insert(
        "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq -",
        &["d2d3", "f3g5", "d2d4"][..],
    );

    // e4 e5 Nf3 Nc6 Bb5
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R b KQkq -",
        &["a7a6", "g8f6"][..],
    );

    // e4 e5 Nf3 Nc6 Bb5 a6
    m.insert(
        "r1bqkbnr/1ppp1ppp/p1n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq -",
        &["b5a4"][..],
    );

    // e4 e5 Nf3 Nc6 Bb5 a6 Ba4
    m.insert(
        "r1bqkbnr/1ppp1ppp/p1n5/4p3/B3P3/5N2/PPPP1PPP/RNBQK2R b KQkq -",
        &["g8f6", "d7d6"][..],
    );

    // e4 e5 Nf3 Nc6 d4
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/4p3/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq -",
        &["e5d4"][..],
    );

    // e4 e5 Nf3 Nc6 d4 exd4
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -",
        &["f3d4"][..],
    );

    // e4 e5 Nf3 Nc6 d4 exd4 Nxd4
    m.insert(
        "r1bqkbnr/pppp1ppp/2n5/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -",
        &["g8f6", "f8c5"][..],
    );

    // e4 c5
    m.insert(
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -",
        &["g1f3", "b1c3", "c2c3"][..],
    );

    // e4 c5 Nf3
    m.insert(
        "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq -",
        &["d7d6", "b8c6", "e7e6"][..],
    );

    // e4 c5 Nf3 d6
    m.insert(
        "rnbqkbnr/pp2pppp/3p4/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -",
        &["d2d4"][..],
    );

    // e4 c5 Nf3 d6 d4
    m.insert(
        "rnbqkbnr/pp2pppp/3p4/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq -",
        &["c5d4"][..],
    );

    // e4 c5 Nf3 d6 d4 cxd4
    m.insert(
        "rnbqkbnr/pp2pppp/3p4/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -",
        &["f3d4"][..],
    );

    // e4 c5 Nf3 d6 d4 cxd4 Nxd4
    m.insert(
        "rnbqkbnr/pp2pppp/3p4/8/3NP3/8/PPP2PPP/RNBQKB1R b KQkq -",
        &["g8f6"][..],
    );

    // e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6
    m.insert(
        "rnbqkb1r/pp2pppp/3p1n2/8/3NP3/8/PPP2PPP/RNBQKB1R w KQkq -",
        &["b1c3"][..],
    );

    // e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3
    m.insert(
        "rnbqkb1r/pp2pppp/3p1n2/8/3NP3/2N5/PPP2PPP/R1BQKB1R b KQkq -",
        &["a7a6", "g7g6", "e7e6"][..],
    );

    // e4 c5 Nf3 Nc6
    m.insert(
        "r1bqkbnr/pp1ppppp/2n5/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq -",
        &["d2d4", "f1b5"][..],
    );

    // e4 c5 Nf3 Nc6 d4
    m.insert(
        "r1bqkbnr/pp1ppppp/2n5/2p5/3PP3/5N2/PPP2PPP/RNBQKB1R b KQkq -",
        &["c5d4"][..],
    );

    // e4 c5 Nf3 Nc6 d4 cxd4
    m.insert(
        "r1bqkbnr/pp1ppppp/2n5/8/3pP3/5N2/PPP2PPP/RNBQKB1R w KQkq -",
        &["f3d4"][..],
    );

    // e4 e6
    m.insert(
        "rnbqkbnr/pppp1ppp/4p3/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -",
        &["d2d4"][..],
    );

    // e4 e6 d4
    m.insert(
        "rnbqkbnr/pppp1ppp/4p3/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq -",
        &["d7d5"][..],
    );

    // e4 e6 d4 d5
    m.insert(
        "rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -",
        &["b1c3", "b1d2", "e4e5"][..],
    );

    // e4 e6 d4 d5 e5
    m.insert(
        "rnbqkbnr/ppp2ppp/4p3/3pP3/3P4/8/PPP2PPP/RNBQKBNR b KQkq -",
        &["c7c5"][..],
    );

    // e4 e6 d4 d5 e5 c5
    m.insert(
        "rnbqkbnr/pp3ppp/4p3/2ppP3/3P4/8/PPP2PPP/RNBQKBNR w KQkq -",
        &["c2c3"][..],
    );

    // e4 e6 d4 d5 e5 c5 c3
    m.insert(
        "rnbqkbnr/pp3ppp/4p3/2ppP3/3P4/2P5/PP3PPP/RNBQKBNR b KQkq -",
        &["b8c6"][..],
    );

    // e4 e6 d4 d5 Nc3
    m.insert(
        "rnbqkbnr/ppp2ppp/4p3/3p4/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -",
        &["g8f6", "f8b4"][..],
    );

    // e4 c6
    m.insert(
        "rnbqkbnr/pp1ppppp/2p5/8/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -",
        &["d2d4"][..],
    );

    // e4 c6 d4
    m.insert(
        "rnbqkbnr/pp1ppppp/2p5/8/3PP3/8/PPP2PPP/RNBQKBNR b KQkq -",
        &["d7d5"][..],
    );

    // e4 c6 d4 d5
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3p4/3PP3/8/PPP2PPP/RNBQKBNR w KQkq -",
        &["b1c3", "e4e5", "e4d5"][..],
    );

    // e4 c6 d4 d5 e5
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3pP3/3P4/8/PPP2PPP/RNBQKBNR b KQkq -",
        &["c8f5"][..],
    );

    // e4 c6 d4 d5 e5 Bf5
    m.insert(
        "rn1qkbnr/pp2pppp/2p5/3pPb2/3P4/8/PPP2PPP/RNBQKBNR w KQkq -",
        &["g1f3", "h2h4", "b1c3"][..],
    );

    // e4 c6 d4 d5 e5 Bf5 Nf3
    m.insert(
        "rn1qkbnr/pp2pppp/2p5/3pPb2/3P4/5N2/PPP2PPP/RNBQKB1R b KQkq -",
        &["e7e6"][..],
    );

    // e4 c6 d4 d5 Nc3
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3p4/3PP3/2N5/PPP2PPP/R1BQKBNR b KQkq -",
        &["d5e4"][..],
    );

    // e4 c6 d4 d5 Nc3 dxe4
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/8/3Pp3/2N5/PPP2PPP/R1BQKBNR w KQkq -",
        &["c3e4"][..],
    );

    // e4 c6 d4 d5 Nc3 dxe4 Nxe4
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/8/3PN3/8/PPP2PPP/R1BQKBNR b KQkq -",
        &["c8f5", "b8d7"][..],
    );

    // e4 c6 d4 d5 exd5
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3P4/3P4/8/PPP2PPP/RNBQKBNR b KQkq -",
        &["c6d5"][..],
    );

    // e4 c6 d4 d5 exd5 cxd5
    m.insert(
        "rnbqkbnr/pp2pppp/8/3p4/3P4/8/PPP2PPP/RNBQKBNR w KQkq -",
        &["f1d3", "c2c4"][..],
    );

    // e4 d5
    m.insert(
        "rnbqkbnr/ppp1pppp/8/3p4/4P3/8/PPPP1PPP/RNBQKBNR w KQkq -",
        &["e4d5"][..],
    );

    // e4 d5 exd5
    m.insert(
        "rnbqkbnr/ppp1pppp/8/3P4/8/8/PPPP1PPP/RNBQKBNR b KQkq -",
        &["d8d5", "g8f6"][..],
    );

    // d4
    m.insert(
        "rnbqkbnr/pppppppp/8/8/3P4/8/PPP1PPPP/RNBQKBNR b KQkq -",
        &["d7d5", "g8f6", "e7e6", "f7f5"][..],
    );

    // d4 d5
    m.insert(
        "rnbqkbnr/ppp1pppp/8/3p4/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -",
        &["c2c4", "g1f3"][..],
    );

    // d4 d5 c4
    m.insert(
        "rnbqkbnr/ppp1pppp/8/3p4/2PP4/8/PP2PPPP/RNBQKBNR b KQkq -",
        &["e7e6", "c7c6", "d5c4"][..],
    );

    // d4 d5 c4 e6
    m.insert(
        "rnbqkbnr/ppp2ppp/4p3/3p4/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -",
        &["b1c3", "g1f3"][..],
    );

    // d4 d5 c4 e6 Nc3
    m.insert(
        "rnbqkbnr/ppp2ppp/4p3/3p4/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -",
        &["g8f6", "c7c6"][..],
    );

    // d4 d5 c4 e6 Nc3 Nf6
    m.insert(
        "rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -",
        &["g1f3", "c1g5", "c4d5"][..],
    );

    // d4 d5 c4 e6 Nc3 Nf6 Nf3
    m.insert(
        "rnbqkb1r/ppp2ppp/4pn2/3p4/2PP4/2N2N2/PP2PPPP/R1BQKB1R b KQkq -",
        &["f8e7", "c7c6"][..],
    );

    // d4 d5 c4 c6
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3p4/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -",
        &["g1f3", "b1c3"][..],
    );

    // d4 d5 c4 c6 Nf3
    m.insert(
        "rnbqkbnr/pp2pppp/2p5/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R b KQkq -",
        &["g8f6"][..],
    );

    // d4 d5 c4 c6 Nf3 Nf6
    m.insert(
        "rnbqkb1r/pp2pppp/2p2n2/3p4/2PP4/5N2/PP2PPPP/RNBQKB1R w KQkq -",
        &["b1c3", "e2e3"][..],
    );

    // d4 d5 c4 dxc4
    m.insert(
        "rnbqkbnr/ppp1pppp/8/8/2pP4/8/PP2PPPP/RNBQKBNR w KQkq -",
        &["g1f3", "e2e3"][..],
    );

    // d4 Nf6
    m.insert(
        "rnbqkb1r/pppppppp/5n2/8/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -",
        &["c2c4", "g1f3"][..],
    );

    // d4 Nf6 c4
    m.insert(
        "rnbqkb1r/pppppppp/5n2/8/2PP4/8/PP2PPPP/RNBQKBNR b KQkq -",
        &["e7e6", "g7g6", "c7c5"][..],
    );

    // d4 Nf6 c4 e6
    m.insert(
        "rnbqkb1r/pppp1ppp/4pn2/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -",
        &["b1c3", "g1f3"][..],
    );

    // d4 Nf6 c4 e6 Nc3
    m.insert(
        "rnbqkb1r/pppp1ppp/4pn2/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -",
        &["f8b4", "d7d5"][..],
    );

    // d4 Nf6 c4 g6
    m.insert(
        "rnbqkb1r/pppppp1p/5np1/8/2PP4/8/PP2PPPP/RNBQKBNR w KQkq -",
        &["b1c3", "g1f3"][..],
    );

    // d4 Nf6 c4 g6 Nc3
    m.insert(
        "rnbqkb1r/pppppp1p/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR b KQkq -",
        &["f8g7", "d7d5"][..],
    );

    // d4 Nf6 c4 g6 Nc3 Bg7
    m.insert(
        "rnbqk2r/ppppppbp/5np1/8/2PP4/2N5/PP2PPPP/R1BQKBNR w KQkq -",
        &["e2e4"][..],
    );

    // d4 Nf6 c4 g6 Nc3 Bg7 e4
    m.insert(
        "rnbqk2r/ppppppbp/5np1/8/2PPP3/2N5/PP3PPP/R1BQKBNR b KQkq -",
        &["d7d6"][..],
    );

    // d4 f5
    m.insert(
        "rnbqkbnr/ppppp1pp/8/5p2/3P4/8/PPP1PPPP/RNBQKBNR w KQkq -",
        &["g1f3", "g2g3", "c2c4"][..],
    );

    // d4 f5 Nf3
    m.insert(
        "rnbqkbnr/ppppp1pp/8/5p2/3P4/5N2/PPP1PPPP/RNBQKB1R b KQkq -",
        &["g8f6", "e7e6"][..],
    );

    // c4
    m.insert(
        "rnbqkbnr/pppppppp/8/8/2P5/8/PP1PPPPP/RNBQKBNR b KQkq -",
        &["e7e5", "c7c5", "g8f6", "e7e6"][..],
    );

    // c4 e5
    m.insert(
        "rnbqkbnr/pppp1ppp/8/4p3/2P5/8/PP1PPPPP/RNBQKBNR w KQkq -",
        &["b1c3", "g2g3"][..],
    );

    // c4 e5 Nc3
    m.insert(
        "rnbqkbnr/pppp1ppp/8/4p3/2P5/2N5/PP1PPPPP/R1BQKBNR b KQkq -",
        &["g8f6", "b8c6"][..],
    );

    // c4 c5
    m.insert(
        "rnbqkbnr/pp1ppppp/8/2p5/2P5/8/PP1PPPPP/RNBQKBNR w KQkq -",
        &["b1c3", "g1f3"][..],
    );

    // Nf3
    m.insert(
        "rnbqkbnr/pppppppp/8/8/8/5N2/PPPPPPPP/RNBQKB1R b KQkq -",
        &["d7d5", "g8f6", "c7c5"][..],
    );

    // Nf3 d5
    m.insert(
        "rnbqkbnr/ppp1pppp/8/3p4/8/5N2/PPPPPPPP/RNBQKB1R w KQkq -",
        &["d2d4", "c2c4", "g2g3"][..],
    );

    m
}

/// Checks opening book for a known move in the current position, randomly selecting among choices.
/// Matches on the first 4 FEN fields (pieces, turn, castling, en-passant) to be independent of move counters.
pub fn get_book_move(board: &Board) -> Option<ChessMove> {
    let book = BOOK.get_or_init(init_book);
    let fen = format!("{}", board);
    let key: String = fen.split_whitespace().take(4).collect::<Vec<_>>().join(" ");

    if let Some(&moves) = book.get(key.as_str()) {
        if !moves.is_empty() {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(0);
            let mut seed = board.get_hash() ^ nanos;
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            seed = seed.wrapping_mul(0x2545F4914F6CDD1D);

            let idx = (seed as usize) % moves.len();
            let chosen_str = moves[idx];
            if let Ok(mv) = ChessMove::from_str(chosen_str) {
                return Some(mv);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_opening_book_returns_legal_moves() {
        let board = Board::default();
        let mv = get_book_move(&board);
        assert!(mv.is_some());
        let mv = mv.unwrap();
        let legal_moves: Vec<ChessMove> = chess::MoveGen::new_legal(&board).collect();
        assert!(legal_moves.contains(&mv), "Book move must be legal");
    }

    #[test]
    fn test_caro_kann_advance_plays_bf5() {
        // After 1. e4 c6 2. d4 d5 3. e5, Black MUST play 3... Bf5 (c8f5)
        let mut b = Board::default();
        for m_str in ["e2e4", "c7c6", "d2d4", "d7d5", "e4e5"] {
            b = b.make_move_new(ChessMove::from_str(m_str).unwrap());
        }
        let mv = get_book_move(&b).expect("Must have book move for Caro-Kann advance");
        assert_eq!(mv.to_string(), "c8f5", "Caro-Kann Advance must play 3... Bf5 to avoid trapped bishop!");
    }

    #[test]
    fn test_white_d4_d5_plays_c4_or_nf3() {
        // After 1. d4 d5, White must play 2. c4 or 2. Nf3 (never 2. Nc3)
        let mut b = Board::default();
        for m_str in ["d2d4", "d7d5"] {
            b = b.make_move_new(ChessMove::from_str(m_str).unwrap());
        }
        let mv = get_book_move(&b).expect("Must have book move for 1. d4 d5");
        assert!(mv.to_string() == "c2c4" || mv.to_string() == "g1f3", "White must play c4 or Nf3, got {}", mv);
    }
}
