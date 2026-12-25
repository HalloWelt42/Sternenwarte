//! Strecken über die Mitteltonkurve: hebt das schwache Licht an und lässt helle Sterne stehen.

/// Je Kanal: alles unter `boden` wird schwarz, `mitte` kommt auf halbe Helligkeit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strecke {
    pub boden: f32,
    pub mitte: f32,
}

impl Strecke {
    pub fn keine() -> Self {
        Self { boden: 0.0, mitte: 0.5 }
    }

    /// Aus Median und Streuung des Himmels: Der Boden liegt 2,8 Streuungen darunter, der Median kommt auf `ziel`.
    pub fn selbst(median: f32, streuung: f32, ziel: f32) -> Self {
        let boden = (median - 2.8 * streuung).clamp(0.0, 0.9);
        let x = (median - boden) / (1.0 - boden);
        Self { boden, mitte: mitte_fuer(x, ziel) }
    }

    #[inline]
    pub fn anwenden(&self, x: f32) -> f32 {
        mittelton(self.mitte, ((x - self.boden) / (1.0 - self.boden)).clamp(0.0, 1.0))
    }
}

/// Kurve durch (0, 0), (`mitte`, 1/2) und (1, 1)
#[inline]
fn mittelton(mitte: f32, x: f32) -> f32 {
    if x <= 0.0 || x >= 1.0 {
        return x.clamp(0.0, 1.0);
    }
    (mitte - 1.0) * x / ((2.0 * mitte - 1.0) * x - mitte)
}

/// Die Mitte, mit der `x` auf `ziel` kommt
fn mitte_fuer(x: f32, ziel: f32) -> f32 {
    if x <= 0.0 || x >= 1.0 {
        return 0.5;
    }
    (x * (ziel - 1.0) / (2.0 * ziel * x - ziel - x)).clamp(1e-5, 1.0 - 1e-5)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn feste_punkte_der_mitteltonkurve() {
        for m in [0.01, 0.3, 0.5, 0.8] {
            assert_eq!((mittelton(m, 0.0), mittelton(m, 1.0)), (0.0, 1.0));
            assert!((mittelton(m, m) - 0.5).abs() < 1e-6);
        }
        assert!((mittelton(0.5, 0.37) - 0.37).abs() < 1e-6);
    }

    #[test]
    fn der_himmel_trifft_sein_ziel() {
        let s = Strecke::selbst(0.01, 0.001, 0.25);
        assert!((s.boden - 0.0072).abs() < 1e-6);
        assert!((s.anwenden(0.01) - 0.25).abs() < 1e-4);
    }
}
