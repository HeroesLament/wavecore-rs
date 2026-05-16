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
//!
//! ## Status
//!
//! Early extraction from the MinuteModem umbrella's `phy_modem`,
//! `dsp_utils`, and `ui_dsp` Rust crates. Content is in flight; the
//! public API will firm up as modules land.

#![cfg_attr(not(feature = "std"), no_std)]

#[cfg(feature = "alloc")]
extern crate alloc;

// Modules will land in subsequent commits as code is migrated in:
//   pub mod constellations;
//   pub mod pulse_shapes;
//   pub mod carriers;
//   pub mod timing;
//   pub mod traits;
//   pub mod fft;
//   pub mod analytic;
//   pub mod meters;
//   pub mod equalizer;
