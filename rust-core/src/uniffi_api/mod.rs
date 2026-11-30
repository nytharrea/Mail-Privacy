//! Typed UniFFI boundary.
//!
//! The records, enums and errors below mirror the pure `nythe_runtime` and
//! `nythe_domain` types so that the core crates stay free of FFI dependencies.
//! Every mapping is an exhaustive `match`, so adding a variant on either side
//! fails to compile until the mirror is updated.

mod core_facade;
mod functions;
mod types;

#[cfg(test)]
mod tests;

pub use core_facade::*;
pub use functions::*;
pub use types::*;
