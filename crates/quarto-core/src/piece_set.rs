use crate::Piece;

use serde::{Serialize, Serializer, Deserialize, Deserializer};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PieceSet(u16);

impl PieceSet {
    /// All 16 pieces available.
    pub fn full() -> Self {
        Self(0xFFFF)
    }

    pub fn empty() -> Self {
        Self(0)
    }

    #[inline]
    pub fn contains(self, piece: Piece) -> bool {
        (self.0 & (1u16 << piece.bits())) != 0
    }

    #[inline]
    pub fn remove(&mut self, piece: Piece) -> bool {
        let is_present = self.contains(piece);
        self.0 &= !(1u16 << piece.bits());
        return is_present;
    }

    #[inline]
    pub fn insert(&mut self, piece: Piece) -> bool {
        let contains = self.contains(piece);
        self.0 |= 1u16 << piece.bits();
        return !contains;
    }

    #[inline]
    pub fn len(self) -> usize {
        self.0.count_ones() as usize
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub fn iter(self) -> impl Iterator<Item = Piece> {
        (0..16)
            .filter(move |&i| (self.0 & (1u16 << i)) != 0)
            .map(|i| Piece(i as u8))
    }
}

impl Serialize for PieceSet {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let pieces: Vec<Piece> = self.iter().collect();
        pieces.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for PieceSet {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Deserialize into Vec<Piece>
        let pieces = Vec::<Piece>::deserialize(deserializer)?;
        let mut set = PieceSet::empty();

        for piece in pieces {
            set.insert(piece);
        }

        Ok(set)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Piece;

    #[test]
    fn empty_set_is_empty() {
        let set = PieceSet::empty();
        assert_eq!(set.len(), 0);
        assert!(set.is_empty());
    }

    #[test]
    fn full_set_contains_all_pieces() {
        let set = PieceSet::full();

        for p in Piece::all() {
            assert!(set.contains(p), "missing piece {:?}", p);
        }

        assert_eq!(set.len(), 16);
    }

    #[test]
    fn insert_works_like_set() {
        let mut set = PieceSet::empty();
        let p = Piece::from_bits(3);

        assert!(set.insert(p));  // newly inserted
        assert!(set.contains(p));
        assert_eq!(set.len(), 1);

        assert!(!set.insert(p)); // already present
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn remove_works_like_set() {
        let mut set = PieceSet::full();
        let p = Piece::from_bits(5);

        assert!(set.remove(p));  // was present
        assert!(!set.contains(p));
        assert_eq!(set.len(), 15);

        assert!(!set.remove(p)); // already removed
        assert_eq!(set.len(), 15);
    }

    #[test]
    fn insert_and_remove_all_pieces() {
        let mut set = PieceSet::empty();

        // Insert all
        for p in Piece::all() {
            set.insert(p);
        }

        assert_eq!(set.len(), 16);

        // Remove all
        for p in Piece::all() {
            assert!(set.remove(p));
        }

        assert!(set.is_empty());
    }

    #[test]
    fn iter_returns_exact_elements() {
        let mut set = PieceSet::empty();
        let pieces = [1, 4, 7, 10];

        for &b in &pieces {
            set.insert(Piece::from_bits(b));
        }

        let collected: Vec<u8> = set.iter().map(|p| p.bits()).collect();

        for &b in &pieces {
            assert!(collected.contains(&b), "missing {}", b);
        }

        assert_eq!(collected.len(), pieces.len());
    }

    #[test]
    fn iter_empty() {
        let set = PieceSet::empty();
        assert_eq!(set.iter().count(), 0);
    }

    #[test]
    fn len_matches_iteration() {
        let mut set = PieceSet::empty();

        for p in Piece::all() {
            set.insert(p);
            assert_eq!(set.len(), set.iter().count());
        }
    }

    #[test]
    fn serialization_roundtrip() {
        let mut set = PieceSet::empty();
        set.insert(Piece::from_bits(2));
        set.insert(Piece::from_bits(9));
        set.insert(Piece::from_bits(14));

        let json = serde_json::to_string(&set).unwrap();
        let deserialized: PieceSet = serde_json::from_str(&json).unwrap();

        assert_eq!(set, deserialized);
    }

    #[test]
    fn deserialize_deduplicates() {
        let json = "[3,3,3,5]";
        let set: PieceSet = serde_json::from_str(json).unwrap();

        assert!(set.contains(Piece::from_bits(3)));
        assert!(set.contains(Piece::from_bits(5)));
        assert_eq!(set.len(), 2);
    }

    #[test]
    fn removing_nonexistent_piece_is_safe() {
        let mut set = PieceSet::empty();
        let p = Piece::from_bits(7);

        assert!(!set.remove(p));
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn inserting_all_then_removing_all_is_identity() {
        let mut set = PieceSet::full();

        for p in Piece::all() {
            set.remove(p);
        }

        assert!(set.is_empty());

        for p in Piece::all() {
            set.insert(p);
        }

        assert_eq!(set, PieceSet::full());
    }
}