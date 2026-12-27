//! Proving-ground harness for `plato-midi-bridge`: runs the README quick-start workload
//! 20 times, asserting its checks every iteration, and prints a deterministic
//! iteration count plus measured wall time. Same count on every machine;
//! elapsed time is the measured part. See docs/THOR-PROVING-GROUND.md.
#![allow(unused_variables, unused_mut)]

use plato_midi_bridge::{EisensteinLattice, StyleVector};

fn main() {
    let iterations: u64 = 20;
    let start = std::time::Instant::now();
    let mut count_checksum: u64 = 0;
    for i in 0..iterations {
        count_checksum += i + 1;
        assert_eq!(EisensteinLattice::interval(0, 7), 5); // C to G, the short way round
        let a = StyleVector::new(&[1.0, 2.0]).unwrap();
        assert_eq!(a.cosine_similarity(&StyleVector::new(&[]).unwrap()), None);
    }
    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    println!(
        "proving_ground crate=plato-midi-bridge iterations={iterations} count_checksum={count_checksum} elapsed_ms={elapsed_ms:.3}"
    );
}
