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

## Installation

```toml
[dependencies]
plato-midi-bridge = "0.2"
```

## Example

See [`examples/basic.rs`](examples/basic.rs) for the smallest working use:

```sh
cargo run --example basic
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/plato-midi-bridge
- crates.io: https://crates.io/crates/plato-midi-bridge
- Sibling crate: [plato-timing](https://crates.io/crates/plato-timing)
- Sibling crate: [plato-runtime-kernel](https://crates.io/crates/plato-runtime-kernel)
- Sibling crate: [plato-tile-room-bridge](https://crates.io/crates/plato-tile-room-bridge)
- Sibling crate: [plato-fleet-graph](https://crates.io/crates/plato-fleet-graph)

## License

MIT
