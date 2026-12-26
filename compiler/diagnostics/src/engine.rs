//! Engine diagnostic: kumpulan, pengurutan, dan rendering.

use crate::codes;
use crate::diagnostic::Diagnostic;
use crate::source_map::SourceMap;

/// Engine diagnostic: memegang satu [`SourceMap`] dan daftar diagnostic yang
/// pernah di-emit, plus rendering ke format DIAGNOSTICS.md.
#[derive(Clone, Debug)]
pub struct DiagnosticEngine {
    sm: SourceMap,
    items: Vec<Diagnostic>,
}

impl DiagnosticEngine {
    /// Engine baru untuk satu peta sumber.
    pub fn new(sm: SourceMap) -> Self {
        Self {
            sm,
            items: Vec::new(),
        }
    }

    /// Peta sumber milik engine ini.
    pub fn source_map(&self) -> &SourceMap {
        &self.sm
    }

    /// Emit satu diagnostic.
    pub fn emit(&mut self, d: Diagnostic) {
        self.items.push(d);
    }

    /// Semua diagnostic dalam urutan emit.
    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.items
    }

    /// `true` bila ada diagnostic ber-severity error; warning dan lint tidak
    /// mengubah hasil ini.
    pub fn has_errors(&self) -> bool {
        self.items
            .iter()
            .any(|d| d.severity == crate::diagnostic::Severity::Error)
    }

    /// Render satu diagnostic ke format DIAGNOSTICS.md (contoh lihat dokumen).
    ///
    /// Span multi-baris dirender caret di baris pertama saja (dipotong sampai
    /// akhir baris); span nol-lebar dirender satu caret.
    pub fn render(&self, d: &Diagnostic) -> String {
        let lc = self.sm.line_col(d.span.start);
        let line_text = self.sm.line_text(lc.line);
        let width = self.sm.caret_width(d.span);
        // Lebar gutter minimum 2 agar cocok dengan contoh DIAGNOSTICS.md.
        let w = 2usize.max(lc.line.to_string().len());
        let gut = " ".repeat(w);
        let mut out = String::new();
        out.push_str(&format!(
            "{}[{}]: {}\n",
            d.severity.as_str(),
            codes::format_code(d.code),
            d.message
        ));
        out.push_str(&format!(
            "  --> {}:{}:{}\n",
            self.sm.filename(),
            lc.line,
            lc.col
        ));
        out.push_str(&format!("{gut} |\n"));
        out.push_str(&format!("{:>w$} | {line_text}\n", lc.line));
        out.push_str(&format!(
            "{gut} | {}{}\n",
            " ".repeat((lc.col as usize).saturating_sub(1)),
            "^".repeat(width)
        ));
        if !d.notes.is_empty() || !d.helps.is_empty() {
            out.push_str(&format!("{gut} |\n"));
        }
        for n in &d.notes {
            out.push_str(&format!("{gut} = catatan: {n}\n"));
        }
        for h in &d.helps {
            out.push_str(&format!("{gut} = bantuan: {h}\n"));
        }
        out
    }

    /// Render semua diagnostic, diurutkan stabil menurut posisi span.
    pub fn render_all(&self) -> String {
        let mut order: Vec<&Diagnostic> = self.items.iter().collect();
        order.sort_by_key(|d| self.sm.line_col(d.span.start));
        order.iter().map(|d| self.render(d)).collect()
    }
}
