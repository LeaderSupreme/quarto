/// Each Quarto piece has exactly 4 binary attributes.
/// This gives 2^4 = 16 unique pieces.
///
/// Attributes:
///   - Size:   Tall | Short
///   - Color:  Light | Dark
///   - Shape:  Round | Square
///   - Top:    Hollow | Solid
///
/// A piece is encoded as a `u8` in range `[0, 15]` where each bit
/// corresponds to one attribute. This compact representation is
/// ideal for bitwise win detection in the bot later.
use serde::{Deserialize, Serialize};
use std::fmt;

/// One of the two states for each binary piece attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Size {
    Tall,
    Short,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Color {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Shape {
    Round,
    Square,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Top {
    Hollow,
    Solid,
}

/// A Quarto piece with four binary attributes.
///
/// Internally stored as a `u8` bitmask:
/// ```text
/// bit 3 (0x8): Size  — 1=Tall,   0=Short
/// bit 2 (0x4): Color — 1=Light,  0=Dark
/// bit 1 (0x2): Shape — 1=Round,  0=Square
/// bit 0 (0x1): Top   — 1=Hollow, 0=Solid
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Piece(pub u8);

impl Piece {
    /// Construct a piece from its four attributes.
    pub fn new(size: Size, color: Color, shape: Shape, top: Top) -> Self {
        let mut bits = 0u8;
        if size == Size::Tall {
            bits |= 0x8;
        }
        if color == Color::Light {
            bits |= 0x4;
        }
        if shape == Shape::Round {
            bits |= 0x2;
        }
        if top == Top::Hollow {
            bits |= 0x1;
        }
        Piece(bits)
    }

    /// Construct a piece directly from its bitmask (0..=15).
    ///
    /// # Panics
    /// Panics if `bits > 15`.
    pub fn from_bits(bits: u8) -> Self {
        assert!(bits <= 15, "Piece bits must be in range 0..=15, got {bits}");
        Piece(bits)
    }

    /// Return the raw bitmask representation.
    #[inline]
    pub fn bits(self) -> u8 {
        self.0
    }

    #[inline]
    pub fn size(self) -> Size {
        match self.0 & 0x8 != 0 {
            true => Size::Tall,
            false => Size::Short
        }
    }

    #[inline]
    pub fn color(self) -> Color {
        match self.0 & 0x4 != 0 {
            true => Color::Light,
            false => Color::Dark
        }
    }

    #[inline]
    pub fn shape(self) -> Shape {
        match self.0 & 0x2 != 0 {
            true => Shape::Round,
            false => Shape::Square
        }
    }

    #[inline]
    pub fn top(self) -> Top {
        match self.0 & 0x1 != 0 {
            true => Top::Hollow,
            false => Top::Solid
        }
    }

    /// Generate all 16 Quarto pieces in canonical order.
    pub fn all() -> [Piece; 16] {
        std::array::from_fn(|i| Piece(i as u8))
    }

    /// Return a short human-readable code for this piece, e.g. "TLRh".
    /// T/S=Tall/Short, L/D=Light/Dark, R/Q=Round/sQuare, H/O=Hollow/sOlid
    pub fn code(self) -> String {
        format!(
            "{}{}{}{}",
            match self.size() {
                Size::Tall => 'T',
                Size::Short => 'S',
            },
            match self.color() {
                Color::Light => 'L',
                Color::Dark => 'D',
            },
            match self.shape() {
                Shape::Round => 'R',
                Shape::Square => 'Q',
            },
            match self.top() {
                Top::Hollow => 'H',
                Top::Solid => 'O',
            },
        )
    }
}

impl fmt::Debug for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Piece({}|{})", self.0, self.code())
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.code())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pieces_are_unique() {
        let pieces = Piece::all();
        let unique: std::collections::HashSet<u8> = pieces.iter().map(|p| p.bits()).collect();
        assert_eq!(unique.len(), 16);
    }

    #[test]
    fn roundtrip_attributes() {
        let p = Piece::new(Size::Tall, Color::Light, Shape::Round, Top::Hollow);
        assert_eq!(p.size(), Size::Tall);
        assert_eq!(p.color(), Color::Light);
        assert_eq!(p.shape(), Shape::Round);
        assert_eq!(p.top(), Top::Hollow);
        assert_eq!(p.bits(), 0xF);
    }

    #[test]
    fn code_format() {
        let p = Piece::new(Size::Tall, Color::Light, Shape::Round, Top::Hollow);
        assert_eq!(p.code(), "TLRH");
        let p2 = Piece::new(Size::Short, Color::Dark, Shape::Square, Top::Solid);
        assert_eq!(p2.code(), "SDQO");
    }
}
