//! Analisis semantik UniLang: name resolution, scope, type checker.
//!
//! F1-05: name resolution dan scope (resolve.rs); F1-06: type checker dasar
//! (typeck.rs). Crate ini tidak boleh bergantung pada runtime maupun backend
//! (AGENT.md).

pub mod resolve;
pub mod typeck;

pub use resolve::{FnResolved, ParamSym, Resolved, Sym, resolve};
pub use typeck::{Checked, FnChecked, FnSig, Ty, check};
