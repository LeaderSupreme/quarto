/// The Quarto board is a 4×4 grid.
/// Each cell either holds a piece or is empty.
///
/// Cells are addressed by `(row, col)` where both are in `0..4`.
/// Internally stored as a flat array of 16 `Option<Piece>` values.
use crate::piece::Piece;
use log::trace;
use serde::{Deserialize, Serialize};
use std::fmt;

/// A position on the 4×4 board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

impl Position {
    /// Create a new position.
    ///
    /// # Panics
    /// Panics in debug mode if row or col >= 4.
    pub fn new(row: usize, col: usize) -> Self {
        debug_assert!(row < 4, "row {row} is out of bounds");
        debug_assert!(col < 4, "col {col} is out of bounds");
        Position { row, col }
    }

    /// Convert to a flat array index.
    #[inline]
    pub fn index(self) -> usize {
        self.row * 4 + self.col
    }

    /// Check whether the position is within the board bounds.
    pub fn is_valid(row: usize, col: usize) -> bool {
        row < 4 && col < 4
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({},{})", self.row, self.col)
    }
}

/// The 4×4 Quarto board.
///
/// Stores `Option<Piece>` per cell.
/// `None` means the cell is empty.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    cells: [Option<Piece>; 16],
}

impl Board {
    /// Create an empty board.
    pub fn empty() -> Self {
        Board { cells: [None; 16] }
    }

    /// Return the piece at a position, or `None` if empty.
    pub fn get(&self, pos: Position) -> Option<Piece> {
        self.cells[pos.index()]
    }

    /// Place a piece on the board.
    ///
    /// Returns `Err` if the cell is already occupied.
    pub fn place(&mut self, pos: Position, piece: Piece) -> Result<(), BoardError> {
        if self.cells[pos.index()].is_some() {
            return Err(BoardError::CellOccupied { pos });
        }
        trace!("Placing piece {} at {}", piece, pos);
        self.cells[pos.index()] = Some(piece);
        Ok(())
    }

    /// Return all empty positions.
    pub fn empty_positions(&self) -> Vec<Position> {
        (0..16)
            .filter(|&i| self.cells[i].is_none())
            .map(|i| Position::new(i / 4, i % 4))
            .collect()
    }

    /// Return all occupied positions.
    pub fn occupied_positions(&self) -> Vec<Position> {
        (0..16)
            .filter(|&i| self.cells[i].is_some())
            .map(|i| Position::new(i / 4, i % 4))
            .collect()
    }

    /// Return the number of placed pieces.
    pub fn piece_count(&self) -> usize {
        self.cells.iter().filter(|c| c.is_some()).count()
    }

    /// Return `true` if the board is completely full.
    pub fn is_full(&self) -> bool {
        self.cells.iter().all(|c| c.is_some())
    }

    /// Return the raw cells slice (for win detection and bot use).
    pub fn cells(&self) -> &[Option<Piece>; 16] {
        &self.cells
    }

    /// Return a specific row as an array of `Option<Piece>`.
    pub fn row(&self, r: usize) -> [Option<Piece>; 4] {
        debug_assert!(r < 4);
        std::array::from_fn(|c| self.cells[r * 4 + c])
    }

    /// Return a specific column as an array of `Option<Piece>`.
    pub fn col(&self, c: usize) -> [Option<Piece>; 4] {
        debug_assert!(c < 4);
        std::array::from_fn(|r| self.cells[r * 4 + c])
    }

    /// Return the main diagonal (top-left to bottom-right).
    pub fn diagonal_main(&self) -> [Option<Piece>; 4] {
        std::array::from_fn(|i| self.cells[i * 4 + i])
    }

    /// Return the anti-diagonal (top-right to bottom-left).
    pub fn diagonal_anti(&self) -> [Option<Piece>; 4] {
        std::array::from_fn(|i| self.cells[i * 4 + (3 - i)])
    }

    /// Return all 10 lines (4 rows + 4 cols + 2 diagonals) for win checking.
    pub fn all_lines(&self) -> [[Option<Piece>; 4]; 10] {
        [
            self.row(0),
            self.row(1),
            self.row(2),
            self.row(3),
            self.col(0),
            self.col(1),
            self.col(2),
            self.col(3),
            self.diagonal_main(),
            self.diagonal_anti(),
        ]
    }
}

impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Board {{")?;
        for r in 0..4 {
            write!(f, "  row {r}: ")?;
            for c in 0..4 {
                match self.cells[r * 4 + c] {
                    Some(p) => write!(f, "{:>5} ", p.code())?,
                    None => write!(f, "  .   ")?,
                }
            }
            writeln!(f)?;
        }
        write!(f, "}}")
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "    0     1     2     3")?;
        for r in 0..4 {
            write!(f, "{r} ")?;
            for c in 0..4 {
                match self.cells[r * 4 + c] {
                    Some(p) => write!(f, " {:>4} ", p.code())?,
                    None => write!(f, "  .    ")?,
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// Errors that can arise from board operations.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BoardError {
    #[error("cell at {pos} is already occupied")]
    CellOccupied { pos: Position },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::piece::{Color, Shape, Size, Top};

    fn p(bits: u8) -> Piece {
        Piece::from_bits(bits)
    }

    #[test]
    fn empty_board_has_16_empty_cells() {
        let board = Board::empty();
        assert_eq!(board.empty_positions().len(), 16);
        assert_eq!(board.piece_count(), 0);
        assert!(!board.is_full());
    }

    #[test]
    fn place_and_retrieve() {
        let mut board = Board::empty();
        let pos = Position::new(1, 2);
        let piece = Piece::new(Size::Tall, Color::Light, Shape::Round, Top::Hollow);
        board.place(pos, piece).unwrap();
        assert_eq!(board.get(pos), Some(piece));
        assert_eq!(board.piece_count(), 1);
    }

    #[test]
    fn double_place_returns_error() {
        let mut board = Board::empty();
        let pos = Position::new(0, 0);
        board.place(pos, p(0)).unwrap();
        assert!(board.place(pos, p(1)).is_err());
    }

    #[test]
    fn rows_cols_diagonals() {
        let mut board = Board::empty();
        for i in 0..4 {
            board.place(Position::new(0, i), p(i as u8)).unwrap();
        }
        let row = board.row(0);
        assert!(row.iter().all(|c| c.is_some()));

        let col = board.col(0);
        assert_eq!(col[0], Some(p(0)));
        assert!(col[1..].iter().all(|c| c.is_none()));
    }
}
