//! Peta sumber: file, teks, dan konversi offset → posisi.

use crate::span::{LineCol, Span};

/// Peta sumber: nama file, teks asli, dan indeks offset awal tiap baris.
#[derive(Clone, Debug)]
pub struct SourceMap {
    filename: String,
    source: String,
    line_starts: Vec<u32>,
}

impl SourceMap {
    /// Bangun peta sumber dan hitung offset awal tiap baris (setelah setiap
    /// `'\n'`). Baris pertama selalu mulai di offset 0.
    pub fn new(filename: impl Into<String>, source: impl Into<String>) -> Self {
        let source = source.into();
        let mut line_starts = vec![0u32];
        for (i, b) in source.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i as u32 + 1);
            }
        }
        Self {
            filename: filename.into(),
            source,
            line_starts,
        }
    }

    /// Nama file sumber.
    pub fn filename(&self) -> &str {
        &self.filename
    }

    /// Teks sumber utuh.
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Panjang sumber dalam byte.
    pub fn source_len(&self) -> u32 {
        self.source.len() as u32
    }

    /// Baris dan kolom karakter (keduanya 1-based) untuk offset byte.
    /// Offset melebihi panjang sumber di-clamp, bukan panic.
    pub fn line_col(&self, offset: u32) -> LineCol {
        let off = (offset as usize).min(self.source.len());
        let idx = self.line_starts.partition_point(|&s| (s as usize) <= off) - 1;
        let start = self.line_starts[idx] as usize;
        let col = self
            .source
            .get(start..off)
            .map(|s| s.chars().count())
            .unwrap_or(0)
            + 1;
        LineCol {
            line: (idx + 1) as u32,
            col: col as u32,
        }
    }

    /// Teks baris ke-`line` (1-based) tanpa akhiran `'\n'` dan `'\r'`.
    /// Baris di luar rentang menghasilkan string kosong.
    pub fn line_text(&self, line: u32) -> &str {
        let idx = (line as usize).saturating_sub(1);
        let Some(&start) = self.line_starts.get(idx) else {
            return "";
        };
        let end = self
            .line_starts
            .get(idx + 1)
            .map(|&e| e as usize)
            .unwrap_or(self.source.len());
        let raw = self.source.get(start as usize..end).unwrap_or("");
        let t = raw.strip_suffix('\n').unwrap_or(raw);
        t.strip_suffix('\r').unwrap_or(t)
    }

    /// Teks di dalam span; menghasilkan string kosong bila batas span tidak
    /// jatuh pada batas karakter UTF-8.
    pub fn span_text(&self, span: Span) -> &str {
        self.source
            .get(span.start as usize..span.end as usize)
            .unwrap_or("")
    }

    /// Lebar caret untuk span (jumlah karakter di baris pertama span), paling
    /// sedikit 1 untuk span nol-lebar.
    pub(crate) fn caret_width(&self, span: Span) -> usize {
        let idx = self
            .line_starts
            .partition_point(|&s| s <= span.start)
            .saturating_sub(1);
        // Batas akhir baris = posisi '\n' (offset sebelum awal baris berikutnya),
        // atau akhir sumber bila ini baris terakhir tanpa '\n'.
        let raw_end = match self.line_starts.get(idx + 1) {
            Some(&next) => next.saturating_sub(1),
            None => self.source.len() as u32,
        };
        let clipped = span.end.min(raw_end);
        let text = self
            .source
            .get(span.start as usize..clipped as usize)
            .unwrap_or("");
        let width = text.chars().count();
        width.max(1)
    }
}
