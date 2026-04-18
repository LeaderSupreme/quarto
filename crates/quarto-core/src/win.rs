use std::u8;

/// Win condition detection for Quarto.
///
/// A line of 4 pieces is a **winning line** if all 4 pieces share at least
/// one attribute in common (e.g., all tall, or all hollow, etc.).
///
/// ## Bitwise approach
///
/// Because each piece is a 4-bit mask where each bit represents an attribute:
///
/// - **AND** of all 4 pieces' bits: a bit set means all pieces have that attribute as `1`.
/// - **AND** of all 4 pieces' **inverted** bits: a bit set means all pieces have that
///   attribute as `0`.
///
/// A win exists if either AND result is non-zero.
use crate::board::Board;
use crate::piece::Piece;
use log::debug;

/// Check whether a line of 4 cells contains a winning combination.
///
/// Returns `true` if all 4 cells are occupied and share at least one attribute.
pub fn line_is_winning(line: &[Option<Piece>; 4]) -> bool {
    // All cells must be occupied.
    let pieces: Vec<u8> = line
        .iter()
        .map(|cell| match cell {
            Some(p) => p.bits(),
            None => return u8::MAX 
        })
        .collect();

    if pieces.iter().any(|&b| b == u8::MAX) {
        return false;
    }

    let and_all: u8 = pieces.iter().copied().fold(0x0F, |acc, b| acc & b);
    let and_inv: u8 = pieces.iter().copied().fold(0x0F, |acc, b| acc & (!b & 0x0F));

    and_all != 0 || and_inv != 0
}

/// Determine the winning line index if any (for highlighting in the UI).
/// Returns `Some(line_index)` where line index follows the order in `Board::all_lines()`:
///   0-3  → rows 0-3
///   4-7  → cols 0-3
///   8    → main diagonal
///   9    → anti diagonal
pub fn winning_line_index(board: &Board) -> Option<usize> {
    let lines = board.all_lines();
    lines.iter().position(|line| line_is_winning(line))
}

/// Check whether the current board position is a win for the last player to move.
pub fn is_win(board: &Board) -> bool {
    let result = winning_line_index(board).is_some();
    if result {
        debug!("Win detected on board:\n{:?}", board);
    }
    result
}

/// Return a descriptive name for a line index (for logging/UI).
pub fn line_name(index: usize) -> &'static str {
    match index {
        0 => "row 0",
        1 => "row 1",
        2 => "row 2",
        3 => "row 3",
        4 => "col 0",
        5 => "col 1",
        6 => "col 2",
        7 => "col 3",
        8 => "main diagonal",
        9 => "anti diagonal",
        _ => "unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{Board, Position};
    use crate::piece::Piece;

    fn p(bits: u8) -> Option<Piece> {
        Some(Piece::from_bits(bits))
    }

    #[test]
    fn all_tall_pieces_win() {
        // bits 8..=15 are all Tall (bit 3 set)
        let line = [p(8), p(9), p(10), p(11)];
        assert!(line_is_winning(&line));
    }

    #[test]
    fn all_hollow_pieces_win() {
        // bits with bit 0 set: 1, 3, 5, 7
        let line = [p(1), p(3), p(5), p(7)];
        assert!(line_is_winning(&line));
    }

    #[test]
    fn no_shared_attribute_does_not_win() {
        // 0=SDQO, 6=SLRH... carefully pick 4 with no shared attribute
        // 0b0000=0, 0b0101=5, 0b1010=10, 0b1111=15
        // AND-all  = 0, AND-inv = 0 → no win
        let line = [p(0), p(5), p(10), p(15)];
        assert!(!line_is_winning(&line));
    }

    #[test]
    fn incomplete_line_does_not_win() {
        let line = [p(0), p(1), p(2), None];
        assert!(!line_is_winning(&line));
    }

    #[test]
    fn win_detected_on_board_row() {
        let mut board = Board::empty();
        // Place 4 Tall pieces (bits 8,9,10,11) in row 0
        for c in 0..4 {
            board
                .place(Position::new(0, c), Piece::from_bits(8 + c as u8))
                .unwrap();
        }
        assert!(is_win(&board));
        assert_eq!(winning_line_index(&board), Some(0)); // row 0
    }

    #[test]
    fn win_detected_on_diagonal() {
        let mut board = Board::empty();
        // Place 4 Solid pieces (bit 0 = 0: 0,2,4,6) on main diagonal
        let solid_pieces = [0u8, 2, 4, 6];
        for (i, &bits) in solid_pieces.iter().enumerate() {
            board
                .place(Position::new(i, i), Piece::from_bits(bits))
                .unwrap();
        }
        assert!(is_win(&board));
        assert_eq!(winning_line_index(&board), Some(8)); // main diagonal
    }
}
