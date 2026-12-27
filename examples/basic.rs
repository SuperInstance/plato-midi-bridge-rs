//! Basic example for `plato-midi-bridge`, from the README quick-start (verified as a doctest where the crate includes it).
#![allow(unused_variables, unused_mut)]

use plato_midi_bridge::{EisensteinLattice, StyleVector};

fn main() {
    assert_eq!(EisensteinLattice::interval(0, 7), 5); // C to G, the short way round
    let a = StyleVector::new(&[1.0, 2.0]).unwrap();
    assert_eq!(a.cosine_similarity(&StyleVector::new(&[]).unwrap()), None);
    println!("plato-midi-bridge basic example ok");
}
