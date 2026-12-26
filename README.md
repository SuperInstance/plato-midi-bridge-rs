# plato-midi-bridge

Small numeric helpers for style data. No MIDI is read here: you bring the numbers.

- `EisensteinLattice`: which of 12 values is largest, and distances round a 12-step clock (note names included).
- `PenroseEncoder`: projects five dimensions to two, and keeps points whose perpendicular projection falls in a disc. It is not a Penrose tiling generator.
- `StyleVector`: cosine similarity and distance for vectors of 109 values.
- `ScaleLevel`: named time windows and the ratio between them.

## Install

```bash
cargo add plato-midi-bridge
```

## Use

```rust
use plato_midi_bridge::{EisensteinLattice, StyleVector};

assert_eq!(EisensteinLattice::interval(0, 7), 5); // C to G, the short way round
let a = StyleVector::new(&[1.0, 2.0]).unwrap();
assert_eq!(a.cosine_similarity(&StyleVector::new(&[]).unwrap()), None);
```

## License

MIT
