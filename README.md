# wavecore-rs

Reusable DSP primitives for HF modem work — constellations, pulse shapes,
carriers, timing, FFT, Hilbert, meters, decision-feedback equalizer.

Extracted from the [MinuteModem](https://github.com/HeroesLament/minutemodem)
umbrella's `phy_modem`, `dsp_utils`, and `ui_dsp` Rust crates as the shared
substrate for higher-level waveform engines (`milwave-rs`, `hamwave-rs`)
and per-platform NIF wrappers.

## Layering

```text
wavecore-rs       <- this crate. DSP primitives only, no protocol knowledge.
    ↑
milwave-rs        <- MIL-STD-188-110D/141D, ALE, STANAG waveforms
hamwave-rs        <- FT8, JS8, RTTY, PSK, MFSK amateur modes
    ↑
NIF wrappers      <- desktop cdylib, Mob staticlib for Android/iOS
    ↑
Elixir / Mob / Desktop applications
```

## Status

Early extraction. The public API will firm up as modules land.

## License

Dual-licensed under MIT or Apache-2.0, at your option.
