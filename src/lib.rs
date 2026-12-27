//! Small numeric helpers named after musical and tiling ideas: the largest of
//! 12 values and distances on a 12-step clock, a projection from five
//! dimensions to two, and comparison of 109-value vectors.
//!
//! No MIDI is read here.
//!
//! # Example
//!
//! ```
//! //! Basic example for `plato-midi-bridge`, from the README quick-start (verified as a doctest where the crate includes it).
//! #![allow(unused_variables, unused_mut)]
//!
//! use plato_midi_bridge::{EisensteinLattice, StyleVector};
//!
//! fn main() {
//!     assert_eq!(EisensteinLattice::interval(0, 7), 5); // C to G, the short way round
//!     let a = StyleVector::new(&[1.0, 2.0]).unwrap();
//!     assert_eq!(a.cosine_similarity(&StyleVector::new(&[]).unwrap()), None);
//!     println!("plato-midi-bridge basic example ok");
//! }
//! ```
//!

mod eisenstein;
mod multiscale;
mod penrose;
mod style;

pub use eisenstein::EisensteinLattice;
pub use multiscale::{inflation_ratio, ScaleLevel};
pub use penrose::{PenroseEncoder, MAX_RADIUS};
pub use style::StyleVector;

/// Golden ratio φ = (1 + √5) / 2
// Written out so that older compilers, without the std constant, still build.
#[allow(clippy::approx_constant)]
pub const PHI: f64 = 1.6180339887498948482045868343656381177;

/// The 5th roots of unity for Penrose projection
pub const FIFTH_ROOTS: [(f64, f64); 5] = [
    (1.0, 0.0),
    (0.30901699437494745, 0.9510565162951535), // e^{2πi/5}
    (-0.8090169943749473, 0.5877852522924732), // e^{4πi/5}
    (-0.8090169943749475, -0.587_785_252_292_473), // e^{6πi/5}
    (0.30901699437494723, -0.9510565162951536), // e^{8πi/5}
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::approx_constant)]
    fn test_phi_precision() {
        assert!((PHI - 1.618033988749895).abs() < 1e-14);
    }

    #[test]
    fn test_fifth_roots_length() {
        assert_eq!(FIFTH_ROOTS.len(), 5);
        for (re, im) in &FIFTH_ROOTS {
            let mag = (re * re + im * im).sqrt();
            assert!(
                (mag - 1.0).abs() < 1e-14,
                "Root magnitude should be 1, got {}",
                mag
            );
        }
    }
}
