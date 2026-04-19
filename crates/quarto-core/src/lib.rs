/// quarto-core: pure game logic crate.
///
/// This crate has zero web/IO dependencies and is designed to be:
///   - Used directly by the bot (Monte Carlo / alpha-beta)
///   - Imported by `quarto-web` for the HTTP API
///   - Fully testable in isolation
///
/// ## Module layout
///
/// ```text
/// piece  — Piece type, 4 binary attributes, bitmask encoding
/// board  — 4×4 board, cell access, line extraction
/// win    — Win condition detection (bitwise attribute comparison)
/// moves  — Move/action types and legal move generation
/// game   — Game state machine (phase, turn logic, outcome)
/// piece_set - Set representation for pieces, more efficient than a HashSet
/// ```
pub mod board;
pub mod game;
pub mod moves;
pub mod piece;
pub mod win;
pub mod piece_set;

// Re-export the most commonly used types for ergonomic imports.
pub use board::{Board, BoardError, Position};
pub use game::{GameError, GameState, Outcome, Phase, Player};
pub use moves::{ChooseAction, PlaceAction, Turn};
pub use piece::Piece;
pub use win::{is_win, line_name, winning_line_index};
