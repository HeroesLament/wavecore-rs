//! wavecore_rs — reusable DSP primitives for HF modem work.
//!
//! This crate is intentionally protocol-agnostic. It provides the
//! building blocks (constellations, pulse shapes, carriers, timing,
//! FFT, Hilbert, meters, equalizer) that higher-level waveform
//! engines (milwave_rs for MIL-STD, hamwave_rs for amateur modes)
//! compose into specific modem standards.
//!
//! ## Layering
//!
//! ```text
//! wavecore_rs       <- this crate. DSP primitives only.
//!     ↑
//! milwave_rs        <- MIL-STD-188-110D/141D, ALE, STANAG
//! hamwave_rs        <- FT8, JS8, RTTY, PSK, MFSK
//!     ↑
//! per-platform NIF wrappers (desktop cdylib, Mob staticlib)
//!     ↑
//! Elixir / Mob / Desktop applications
//! ```

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod complex;
pub mod traits;
pub mod constellations;
pub mod pulse_shapes;
pub mod carriers;
pub mod timing;
pub mod utils;

// Re-exports for ergonomic downstream use.
pub use complex::Complex;
pub use traits::{Constellation, PulseShape, Carrier, SymbolTiming};
pub use constellations::{Bpsk, Qpsk, Psk8, Qam16, Qam32, Qam64};
pub use pulse_shapes::RootRaisedCosine;
pub use carriers::Nco;
pub use timing::FixedTiming;
