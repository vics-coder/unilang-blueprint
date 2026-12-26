//! Diagnostics compiler UniLang: kode stabil, severity, span, pesan, saran.
//!
//! Crate ini tidak boleh bergantung pada modul compiler lain (ARCHITECTURE.md).
//! Format tampilan dan daftar kode: [DIAGNOSTICS.md](../../docs/spec/DIAGNOSTICS.md).
//!
//! Rentang: `UL00xx` leksikal/sintaks, `UL01xx` nama, `UL02xx` tipe,
//! `UL03xx` ownership, `UL04xx` target/FFI, `UL90xx` kapabilitas compiler.

pub mod codes;

mod diagnostic;
mod engine;
mod source_map;
mod span;

pub use diagnostic::{Diagnostic, Severity};
pub use engine::DiagnosticEngine;
pub use source_map::SourceMap;
pub use span::{LineCol, Span};
