/// Move representation and generation for Quarto.
///
/// A full Quarto turn consists of two steps:
///   1. **Place** the piece that your *opponent* handed you onto the board.
///   2. **Choose** a piece from the remaining pool to hand to the *opponent*.
use crate::board::Position;
use crate::piece::Piece;
use serde::{Deserialize, Serialize};

/// Place a piece (that was already selected by the previous player) at a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlaceAction {
    pub position: Position,
    pub piece: Piece,
}

/// Choose a piece from the pool to hand to the opponent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ChooseAction {
    pub piece: Piece,
}

/// A complete turn = place the current piece, then choose the next piece for
/// the opponent (unless the game is already over after placing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Turn {
    pub place: PlaceAction,
    /// `None` when the game ends immediately after placing (win or draw).
    pub choose: Option<ChooseAction>,
}

/// Generate all legal placements for a given piece on the board.
///
/// A placement is legal if and only if the target cell is empty.
pub fn legal_placements(piece: Piece, empty_positions: &[Position]) -> Vec<PlaceAction> {
    empty_positions
        .iter()
        .map(|&position| PlaceAction { position, piece })
        .collect()
}

/// Generate all legal piece choices from a pool of remaining pieces.
pub fn legal_choices(pool: &[Piece]) -> Vec<ChooseAction> {
    pool.iter().map(|&piece| ChooseAction { piece }).collect()
}
