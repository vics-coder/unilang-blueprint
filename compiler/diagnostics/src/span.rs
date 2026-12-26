//! Span dan posisi dalam sumber.

/// Span setengah-terbuka `[start, end)` dalam **offset byte** terhadap teks
/// sumber. `start == end` adalah span nol-lebar (mis. posisi EOF).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// Offset byte awal (inklusif).
    pub start: u32,
    /// Offset byte akhir (eksklusif).
    pub end: u32,
}

impl Span {
    /// Span baru. Bila `start > end`, keduanya ditukar agar invarian terjaga.
    pub fn new(start: u32, end: u32) -> Self {
        if start <= end {
            Self { start, end }
        } else {
            Self {
                start: end,
                end: start,
            }
        }
    }

    /// Gabungan dua span: dari awal terkecil sampai akhir terbesar.
    pub fn merge(self, other: Span) -> Span {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

/// Posisi 1-based dalam sumber: nomor baris dan kolom karakter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LineCol {
    /// Nomor baris (1-based).
    pub line: u32,
    /// Kolom karakter (1-based); tab dihitung satu karakter.
    pub col: u32,
}
