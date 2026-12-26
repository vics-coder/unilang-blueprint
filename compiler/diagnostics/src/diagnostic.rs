//! Nilai diagnostic: severity, kode, pesan, span.

use crate::span::Span;

/// Tingkat keparahan diagnostic. Hanya [`Severity::Error`] memengaruhi kode
/// keluar compiler; `lint` tidak (DIAGNOSTICS.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Error: program ditolak.
    Error,
    /// Warning: program tetap diterima.
    Warning,
    /// Lint: catatan gaya; tidak memengaruhi kode keluar.
    Lint,
}

impl Severity {
    /// Nama severity sesuai DIAGNOSTICS.md.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Lint => "lint",
        }
    }
}

/// Satu diagnostic: kode stabil, severity, span utama, pesan, catatan dan
/// bantuan opsional.
#[derive(Clone, Debug)]
pub struct Diagnostic {
    /// Tingkat keparahan.
    pub severity: Severity,
    /// Kode stabil tanpa prefiks `UL` (mis. 201 untuk `UL0201`).
    pub code: u32,
    /// Pesan satu baris.
    pub message: String,
    /// Span utama (wajib: diagnostic harus ber-span, AGENT.md).
    pub span: Span,
    /// Catatan tambahan, dirender sebagai `= catatan:`.
    pub notes: Vec<String>,
    /// Saran perbaikan, dirender sebagai `= bantuan:`.
    pub helps: Vec<String>,
}

impl Diagnostic {
    /// Diagnostic error baru.
    pub fn error(code: u32, span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Error,
            code,
            message: message.into(),
            span,
            notes: Vec::new(),
            helps: Vec::new(),
        }
    }

    /// Diagnostic warning baru.
    pub fn warning(code: u32, span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Warning,
            ..Self::error(code, span, message)
        }
    }

    /// Diagnostic lint baru.
    pub fn lint(code: u32, span: Span, message: impl Into<String>) -> Self {
        Self {
            severity: Severity::Lint,
            ..Self::error(code, span, message)
        }
    }

    /// Tambah satu catatan (`= catatan:`).
    pub fn with_note(mut self, text: impl Into<String>) -> Self {
        self.notes.push(text.into());
        self
    }

    /// Tambah satu bantuan (`= bantuan:`).
    pub fn with_help(mut self, text: impl Into<String>) -> Self {
        self.helps.push(text.into());
        self
    }
}
