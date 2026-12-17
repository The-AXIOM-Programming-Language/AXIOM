//! AXIOM's Rust-native compiler frontend and computational-neuroscience runtime.
//!
//! This crate is the supported implementation surface for the AXIOM toolchain.
//! The binary in `main.rs` is intentionally a thin CLI over this library.

pub mod eeg;
pub mod edf;
pub mod edf_data;
pub mod language;
pub mod simulation;
pub mod units;

/// Version of the AXIOM toolchain, taken from Cargo package metadata.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
