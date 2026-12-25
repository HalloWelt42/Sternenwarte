//! Tonwertkurve durch frei gesetzte Punkte. Die Steigungen sind so begrenzt (Fritsch-Carlson), dass die Kurve zwischen
//! zwei Punkten nie über sie hinausschießt.

#[derive(Clone, Debug, PartialEq)]
pub struct Kurve {
    pub punkte: Vec<[f32; 2]>,
    steigungen: Vec<f32>,
}

impl Kurve {
    pub fn gerade() -> Self {
        Self::neu(&[[0.0, 0.0], [1.0, 1.0]])
    }

    /// Sortiert die Punkte, holt sie in den gültigen Bereich und lässt fast gleiche Stellen weg.
    pub fn neu(punkte: &[[f32; 2]]) -> Self {
        let mut alle: Vec<[f32; 2]> =
            punkte.iter().filter(|p| p.iter().all(|w| w.is_finite())).map(|p| p.map(|w| w.clamp(0.0, 1.0))).collect();
        alle.sort_by(|a, b| a[0].total_cmp(&b[0]));
        alle.dedup_by(|b, a| b[0] - a[0] < 1e-4);
        if alle.len() < 2 {
            alle = vec![[0.0, 0.0], [1.0, 1.0]];
        }
        let steigungen = steigungen(&alle);
        Self { punkte: alle, steigungen }
    }

    pub fn an(&self, x: f32) -> f32 {
        let p = &self.punkte;
        // Außerhalb der äußeren Punkte geht es waagerecht weiter
        let x = x.clamp(p[0][0], p[p.len() - 1][0]);
        let i = p[1..p.len() - 1].iter().take_while(|q| x > q[0]).count();
        let ([x0, y0], [x1, y1]) = (p[i], p[i + 1]);
        let h = x1 - x0;
        let t = (x - x0) / h;
        let (t2, t3) = (t * t, t * t * t);
        let y = (2.0 * t3 - 3.0 * t2 + 1.0) * y0
            + (t3 - 2.0 * t2 + t) * h * self.steigungen[i]
            + (3.0 * t2 - 2.0 * t3) * y1
            + (t3 - t2) * h * self.steigungen[i + 1];
        y.clamp(0.0, 1.0)
    }
}

fn steigungen(p: &[[f32; 2]]) -> Vec<f32> {
    let sehnen: Vec<f32> = p.windows(2).map(|w| (w[1][1] - w[0][1]) / (w[1][0] - w[0][0])).collect();
    let mut m = vec![sehnen[0]; p.len()];
    m[p.len() - 1] = sehnen[sehnen.len() - 1];
    for i in 1..sehnen.len() {
        m[i] = if sehnen[i - 1] * sehnen[i] <= 0.0 { 0.0 } else { (sehnen[i - 1] + sehnen[i]) / 2.0 };
    }
    for (i, &d) in sehnen.iter().enumerate() {
        if d == 0.0 {
            (m[i], m[i + 1]) = (0.0, 0.0);
            continue;
        }
        let (a, b) = (m[i] / d, m[i + 1] / d);
        let s = a * a + b * b;
        if s > 9.0 {
            let kuerzen = 3.0 / s.sqrt();
            (m[i], m[i + 1]) = (kuerzen * a * d, kuerzen * b * d);
        }
    }
    m
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn geht_durch_ihre_punkte_und_steigt_immer() {
        let punkte = [[0.0, 0.0], [0.15, 0.18], [0.5, 0.60], [0.85, 0.93], [1.0, 1.0]];
        let kurve = Kurve::neu(&punkte);
        for [x, y] in punkte {
            assert!((kurve.an(x) - y).abs() < 1e-5);
        }
        let werte: Vec<f32> = (0..=1000).map(|i| kurve.an(i as f32 / 1000.0)).collect();
        assert!(werte.windows(2).all(|w| w[1] >= w[0]));
    }

    #[test]
    fn schiesst_an_steilen_stellen_nicht_ueber() {
        let kurve = Kurve::neu(&[[0.0, 0.0], [0.4, 0.1], [0.45, 0.9], [1.0, 0.92]]);
        assert!((400..=450).all(|i| (0.0999..=0.9001).contains(&kurve.an(i as f32 / 1000.0))));
    }

    #[test]
    fn unsinnige_punkte_ergeben_die_gerade() {
        assert_eq!(Kurve::neu(&[]), Kurve::gerade());
        assert_eq!(Kurve::neu(&[[0.5, 0.5], [0.5, 0.7], [f32::NAN, 0.0]]), Kurve::gerade());
    }
}
