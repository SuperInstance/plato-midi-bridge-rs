/// 109-dimensional musical style vector.

#[derive(Debug, Clone)]
pub struct StyleVector {
    pub dims: [f64; 109],
}

impl StyleVector {
    /// Up to 109 finite values; missing ones are 0. `None` for more values or
    /// a value that is not finite.
    pub fn new(data: &[f64]) -> Option<Self> {
        if data.len() > 109 || !data.iter().all(|x| x.is_finite()) {
            return None;
        }
        let mut dims = [0.0; 109];
        dims[..data.len()].copy_from_slice(data);
        Some(StyleVector { dims })
    }

    /// From -1 (opposite) to 1 (same direction). `None` if either vector is all
    /// zeros or holds a value that is not finite.
    pub fn cosine_similarity(&self, other: &StyleVector) -> Option<f64> {
        // Scaling by the largest entry first keeps the squares in range.
        let unit = |v: &[f64; 109]| {
            let top = v.iter().fold(0.0f64, |m, x| m.max(x.abs()));
            if top == 0.0 || !v.iter().all(|x| x.is_finite()) {
                return None;
            }
            let scaled = v.map(|x| x / top);
            let norm = scaled.iter().map(|a| a * a).sum::<f64>().sqrt();
            Some(scaled.map(|x| x / norm))
        };
        let (a, b) = (unit(&self.dims)?, unit(&other.dims)?);
        let dot: f64 = a.iter().zip(b.iter()).map(|(a, b)| a * b).sum();
        Some(dot.clamp(-1.0, 1.0))
    }

    /// Euclidean distance
    pub fn euclidean_distance(&self, other: &StyleVector) -> f64 {
        self.dims
            .iter()
            .zip(other.dims.iter())
            .map(|(a, b)| (a - b) * (a - b))
            .sum::<f64>()
            .sqrt()
    }

    /// Reduce to 5-dim style primitives using positions 0-108:
    /// pitch_complexity: avg of dims 0-47 (first 48 pitch bins)
    /// timing_expressiveness: dims 48-55 (timing-related features)
    /// velocity_energy: dims 56-63 (velocity-related)
    /// articulation_clarity: dims 64-71 (articulation)
    /// timbral_breadth: dims 72-79 (timbre/register)
    pub fn to_5d(&self) -> [f64; 5] {
        let pitch = self.dims[..48].iter().sum::<f64>() / 48.0 * 12.0;
        let timing = self.dims[48..56].iter().sum::<f64>() / 8.0 * 100.0;
        let velocity = self.dims[56..64].iter().sum::<f64>() / 8.0;
        let articulation = 1.0 - (self.dims[64..72].iter().sum::<f64>() / 8.0);
        let timbre = self.dims[72..80].iter().sum::<f64>() / 8.0;
        [pitch, timing, velocity, articulation, timbre]
    }

    /// Reduce to 12-dim Eisenstein coupling vector
    pub fn to_12d(&self) -> [f64; 12] {
        let mut coupling = [0.0; 12];
        coupling.copy_from_slice(&self.dims[..12]);
        coupling
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EisensteinLattice;

    #[test]
    fn test_style_vector_creation() {
        let data = vec![0.5; 109];
        let v = StyleVector::new(&data).unwrap();
        assert!((v.dims[0] - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_cosine_similarity_identical() {
        let data: Vec<f64> = (0..109).map(|i| (i as f64) / 109.0).collect();
        let v1 = StyleVector::new(&data).unwrap();
        let v2 = StyleVector::new(&data).unwrap();
        assert!((v1.cosine_similarity(&v2).unwrap() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_5d_reduction() {
        let data: Vec<f64> = (0..109).map(|i| (i as f64) / 50.0).collect();
        let v = StyleVector::new(&data).unwrap();
        let d5 = v.to_5d();
        assert_eq!(d5.len(), 5);
        for val in &d5 {
            assert!(val.is_finite());
        }
    }

    #[test]
    fn test_eisenstein_chamber_from_style() {
        let data: Vec<f64> = (0..109)
            .map(|i| if i < 12 { (i + 1) as f64 / 12.0 } else { 0.0 })
            .collect();
        let v = StyleVector::new(&data).unwrap();
        let coupling = v.to_12d();
        let chamber = EisensteinLattice::chamber(&coupling).unwrap();
        assert!(chamber < 12);
    }

    #[test]
    fn a_zero_vector_has_no_direction() {
        let v1 = StyleVector::new(&[1.0; 109]).unwrap();
        let v2 = StyleVector::new(&[0.0; 109]).unwrap();
        assert_eq!(v1.cosine_similarity(&v2), None);
    }
}
