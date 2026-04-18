/// Quarto game state machine.
///
/// Models the full lifecycle of a game:
///   - Tracks the board, the piece pool, current player, and which piece is
///     "in hand" (selected by the previous player to be placed this turn).
///   - Enforces the turn structure: Choose → Place → Choose → ...
///   - Exposes a clean API for both the interactive UI and the future bot.
///
/// ## Turn structure recap
///
/// ```text
/// Phase::ChoosePiece  →  current player picks a piece for the opponent
/// Phase::PlacePiece   →  current player places the piece handed to them
/// ```
///
/// On the very first turn, there is no piece in hand, so the game starts in
/// `Phase::ChoosePiece`.
use crate::board::Board;
use crate::moves::{ChooseAction, PlaceAction};
use crate::piece::Piece;
use crate::win::{is_win, winning_line_index};
use log::{debug, info};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Which action the current player must take next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// Current player must choose a piece from the pool for the opponent.
    ChoosePiece,
    /// Current player must place the piece that was handed to them.
    PlacePiece,
}

/// Which player is currently active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Player {
    One,
    Two,
}

impl Player {
    pub fn other(self) -> Player {
        match self {
            Player::One => Player::Two,
            Player::Two => Player::One,
        }
    }
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Player::One => write!(f, "Player 1"),
            Player::Two => write!(f, "Player 2"),
        }
    }
}

/// Terminal outcome of the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The given player placed the winning piece.
    Win(Player),
    /// Board is full with no winning line.
    Draw,
}

/// Complete game state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameState {
    pub board: Board,
    /// Pieces not yet placed or chosen.
    pub pool: HashSet<u8>,
    /// The piece currently "in hand" (must be placed this turn), if any.
    pub piece_in_hand: Option<Piece>,
    /// The player whose turn it is.
    pub current_player: Player,
    /// Whether to place or choose.
    pub phase: Phase,
    /// `Some` once the game has ended.
    pub outcome: Option<Outcome>,
    /// Index of the winning line (for UI highlighting), if any.
    pub winning_line: Option<usize>,
}

/// Errors from illegal game actions.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GameError {
    #[error("the game is already over")]
    GameOver,
    #[error("wrong phase: expected {expected:?}, got {got:?}")]
    WrongPhase { expected: Phase, got: Phase },
    #[error("piece {0} is not available in the pool")]
    PieceNotInPool(u8),
    #[error("board error: {0}")]
    Board(#[from] crate::board::BoardError),
}

impl GameState {
    /// Start a new game.
    pub fn new() -> Self {
        let pool: HashSet<u8> = (0..16).collect();
        info!("New Quarto game started. Pool has {} pieces.", pool.len());
        GameState {
            board: Board::empty(),
            pool,
            piece_in_hand: None,
            current_player: Player::One,
            phase: Phase::ChoosePiece,
            outcome: None,
            winning_line: None,
        }
    }

    /// Return whether the game has ended.
    pub fn is_over(&self) -> bool {
        self.outcome.is_some()
    }

    /// Return all pieces currently available in the pool.
    pub fn available_pieces(&self) -> Vec<Piece> {
        let mut pieces: Vec<Piece> = self.pool.iter()
            .map(|&b| Piece::from_bits(b))
            .collect();
        pieces.sort_by_key(|p| p.bits());
        pieces
    }

    /// **Action: Choose a piece** for the opponent to place next turn.
    ///
    /// Removes the piece from the pool and transitions to `PlacePiece`,
    /// passing the turn to the other player.
    pub fn choose_piece(&mut self, action: ChooseAction) -> Result<(), GameError> {
        self.guard_not_over()?;
        self.guard_phase(Phase::ChoosePiece)?;

        let bits = action.piece.bits();
        if !self.pool.remove(&bits) {
            return Err(GameError::PieceNotInPool(bits));
        }

        debug!(
            "{} chose piece {} for opponent",
            self.current_player, action.piece
        );

        self.piece_in_hand = Some(action.piece);
        self.phase = Phase::PlacePiece;
        self.current_player = self.current_player.other();

        info!(
            "Piece {} handed to {}. Pool size: {}",
            action.piece,
            self.current_player,
            self.pool.len()
        );

        Ok(())
    }

    /// **Action: Place** the piece currently in hand onto the board.
    ///
    /// After placing, checks for a win or draw and updates the outcome.
    /// If the game continues, transitions to `ChoosePiece`.
    pub fn place_piece(&mut self, action: PlaceAction) -> Result<(), GameError> {
        self.guard_not_over()?;
        self.guard_phase(Phase::PlacePiece)?;

        let piece = self
            .piece_in_hand
            .expect("piece_in_hand must be Some in PlacePiece phase");

        debug!(
            "{} placing piece {} at {}",
            self.current_player, piece, action.position
        );

        self.board.place(action.position, piece)?;
        self.piece_in_hand = None;

        // Check win condition.
        if is_win(&self.board) {
            let winner = self.current_player;
            self.winning_line = winning_line_index(&self.board);
            self.outcome = Some(Outcome::Win(winner));
            info!(
                "Game over — {} wins! Winning line: {:?}",
                winner, self.winning_line
            );
            return Ok(());
        }

        // Check draw condition.
        if self.board.is_full() || self.pool.is_empty() {
            self.outcome = Some(Outcome::Draw);
            info!("Game over — draw.");
            return Ok(());
        }

        // Game continues.
        self.phase = Phase::ChoosePiece;
        debug!(
            "{} now chooses a piece. {} pieces remain in pool.",
            self.current_player,
            self.pool.len()
        );

        Ok(())
    }

    // --- Guard helpers -------------------------------------------------------

    fn guard_not_over(&self) -> Result<(), GameError> {
        if self.is_over() {
            Err(GameError::GameOver)
        } else {
            Ok(())
        }
    }

    fn guard_phase(&self, expected: Phase) -> Result<(), GameError> {
        if self.phase != expected {
            Err(GameError::WrongPhase {
                expected,
                got: self.phase,
            })
        } else {
            Ok(())
        }
    }
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Position;
    use crate::piece::Piece;

    fn choose(bits: u8) -> ChooseAction {
        ChooseAction {
            piece: Piece::from_bits(bits),
        }
    }

    fn place(row: usize, col: usize, bits: u8) -> PlaceAction {
        PlaceAction {
            position: Position::new(row, col),
            piece: Piece::from_bits(bits),
        }
    }

    #[test]
    fn new_game_initial_state() {
        let g = GameState::new();
        assert_eq!(g.phase, Phase::ChoosePiece);
        assert_eq!(g.current_player, Player::One);
        assert_eq!(g.pool.len(), 16);
        assert!(g.piece_in_hand.is_none());
        assert!(g.outcome.is_none());
    }

    #[test]
    fn full_first_turn() {
        let mut g = GameState::new();
        // Player 1 chooses piece 5 for Player 2
        g.choose_piece(choose(5)).unwrap();
        assert_eq!(g.current_player, Player::Two);
        assert_eq!(g.phase, Phase::PlacePiece);
        assert_eq!(g.piece_in_hand, Some(Piece::from_bits(5)));
        assert_eq!(g.pool.len(), 15);

        // Player 2 places piece 5
        g.place_piece(place(0, 0, 5)).unwrap();
        assert_eq!(g.phase, Phase::ChoosePiece);
        assert_eq!(g.current_player, Player::Two);
    }

    #[test]
    fn wrong_phase_error() {
        let mut g = GameState::new();
        // Try to place before choosing
        let err = g.place_piece(place(0, 0, 0));
        assert!(matches!(err, Err(GameError::WrongPhase { .. })));
    }

    #[test]
    fn win_scenario() {
        let mut g = GameState::new();
        // Force a win: place 4 Tall pieces (8,9,10,11) in row 0.
        // We need to alternate choose/place properly.
        let tall_pieces = [8u8, 9, 10, 11];
        for (i, &bits) in tall_pieces.iter().enumerate() {
            g.choose_piece(choose(bits)).unwrap();
            g.place_piece(place(0, i, bits)).unwrap();
            if g.is_over() {
                break;
            }
        }
        assert!(g.is_over());
        assert!(matches!(g.outcome, Some(Outcome::Win(_))));
    }

    #[test]
    fn piece_not_in_pool_error() {
        let mut g = GameState::new();
        g.choose_piece(choose(0)).unwrap();
        g.place_piece(place(0, 0, 0)).unwrap();
        // Try to choose piece 0 again — already used
        let err = g.choose_piece(choose(0));
        assert!(matches!(err, Err(GameError::PieceNotInPool(0))));
    }
}
