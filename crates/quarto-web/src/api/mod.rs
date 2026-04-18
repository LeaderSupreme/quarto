/// HTTP API data transfer objects.
///
/// These types are the contract between the Rust server and the JS frontend.
/// They are intentionally separate from the core domain types to keep the
/// API surface stable even if internals change.
use quarto_core::{Outcome, Phase, Player};
use serde::{Deserialize, Serialize};

// ── Request types ─────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ChoosePieceRequest {
    pub game_id: String,
    /// Bitmask of the chosen piece (0..=15).
    pub piece_bits: u8,
}

#[derive(Debug, Deserialize)]
pub struct PlacePieceRequest {
    pub game_id: String,
    pub row: usize,
    pub col: usize,
}

// ── Response types ────────────────────────────────────────────────────────────

/// A cell in the serialized board grid.
#[derive(Debug, Serialize)]
pub struct CellDto {
    pub row: usize,
    pub col: usize,
    /// `None` if empty, otherwise the piece bitmask.
    pub piece_bits: Option<u8>,
    /// Short 4-char code like "TLRH", or `null` if empty.
    pub piece_code: Option<String>,
}

/// Full game state as returned by the API.
#[derive(Debug, Serialize)]
pub struct GameStateDto {
    pub game_id: String,
    pub board: Vec<CellDto>,
    pub pool: Vec<PieceDto>,
    pub piece_in_hand: Option<PieceDto>,
    pub current_player: PlayerDto,
    pub phase: PhaseDto,
    pub outcome: Option<OutcomeDto>,
    /// Line index (0..9) of the winning line, for UI highlighting.
    pub winning_line: Option<usize>,
    pub turn_number: usize,
}

#[derive(Debug, Serialize)]
pub struct PieceDto {
    pub bits: u8,
    pub code: String,
    pub size: &'static str,
    pub color: &'static str,
    pub shape: &'static str,
    pub top: &'static str,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PhaseDto {
    ChoosePiece,
    PlacePiece,
}

#[derive(Debug, Serialize)]
pub enum PlayerDto {
    One,
    Two,
}

#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OutcomeDto {
    Win { winner: PlayerDto },
    Draw,
}

/// Error response body.
#[derive(Debug, Serialize)]
pub struct ErrorDto {
    pub error: String,
}

// ── Conversions ───────────────────────────────────────────────────────────────

impl From<Phase> for PhaseDto {
    fn from(p: Phase) -> Self {
        match p {
            Phase::ChoosePiece => PhaseDto::ChoosePiece,
            Phase::PlacePiece => PhaseDto::PlacePiece,
        }
    }
}

impl From<Player> for PlayerDto {
    fn from(p: Player) -> Self {
        match p {
            Player::One => PlayerDto::One,
            Player::Two => PlayerDto::Two,
        }
    }
}

impl From<Outcome> for OutcomeDto {
    fn from(o: Outcome) -> Self {
        match o {
            Outcome::Win(p) => OutcomeDto::Win { winner: p.into() },
            Outcome::Draw => OutcomeDto::Draw,
        }
    }
}

impl PieceDto {
    pub fn from_piece(piece: quarto_core::Piece) -> Self {
        use quarto_core::piece::{Color, Shape, Size, Top};
        PieceDto {
            bits: piece.bits(),
            code: piece.code(),
            size: match piece.size() {
                Size::Tall => "tall",
                Size::Short => "short",
            },
            color: match piece.color() {
                Color::Light => "light",
                Color::Dark => "dark",
            },
            shape: match piece.shape() {
                Shape::Round => "round",
                Shape::Square => "square",
            },
            top: match piece.top() {
                Top::Hollow => "hollow",
                Top::Solid => "solid",
            },
        }
    }
}
