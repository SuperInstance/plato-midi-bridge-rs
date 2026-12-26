# Changelog

## 0.2.0

- The perpendicular projection had the wrong sign on its last two sines.
- `interval` works for any number instead of overflowing.
- `StyleVector::new` returns `None` for more than 109 or non-finite values instead of dropping them. `cosine_similarity` ranges from -1 to 1 and is `None` for a zero vector (an old test expected 0 and was corrected).
- `chamber` returns `None` for NaN. `generate_dense_tiling` lists each distinct point once and returns `None` for a radius outside 0 to 8. `inflation_ratio` is now public and returns an `Option`.
- The description says what the crate does: it reads no MIDI.
- Licence in Cargo.toml is MIT, matching the LICENSE file. Repository link corrected. CI added.
