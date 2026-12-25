//! Sterne finden und ihre Lage auf Bruchteile eines Pixels bestimmen.

use crate::statistik::{median, stichprobe, streuung};
use rayon::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stern {
    pub x: f32,
    pub y: f32,
    pub licht: f32,
}

/// So viele Sterne reichen, um Aufnahmen aufeinander auszurichten
const HOECHSTENS: usize = 80;
/// Hellere Sterne in dieser Nähe verdecken schwächere
const ABSTAND: f32 = 12.0;
const SCHWELLE: f32 = 6.0;
/// Umkreis für den Schwerpunkt
const UMKREIS: usize = 3;

/// Die hellsten Sterne, der hellste zuerst. Einzelne heiße Pixel haben keinen Hof und zählen nicht.
pub fn finden(licht: &[f32], breite: usize) -> Vec<Stern> {
    let hoehe = licht.len() / breite;
    if breite <= 2 * UMKREIS + 1 || hoehe <= 2 * UMKREIS + 1 {
        return Vec::new();
    }
    let mut probe = stichprobe(licht);
    let himmel = median(&mut probe);
    let schwelle = himmel + SCHWELLE * streuung(&probe, himmel).max(1e-3);
    let mut funde: Vec<(usize, usize, f32)> = (UMKREIS..hoehe - UMKREIS)
        .into_par_iter()
        .flat_map_iter(|y| {
            (UMKREIS..breite - UMKREIS).filter_map(move |x| {
                let i = y * breite + x;
                let spitze = licht[i];
                if spitze <= schwelle {
                    return None;
                }
                let nachbarn = [
                    licht[i - breite - 1],
                    licht[i - breite],
                    licht[i - breite + 1],
                    licht[i - 1],
                    licht[i + 1],
                    licht[i + breite - 1],
                    licht[i + breite],
                    licht[i + breite + 1],
                ];
                let hof: f32 = nachbarn.iter().map(|n| n - himmel).sum();
                let hoechste = nachbarn.iter().all(|&n| spitze >= n);
                (hoechste && hof > 1.6 * (spitze - himmel)).then_some((x, y, spitze))
            })
        })
        .collect();
    funde.par_sort_unstable_by(|a, b| b.2.total_cmp(&a.2).then(a.1.cmp(&b.1)).then(a.0.cmp(&b.0)));

    let mut sterne: Vec<Stern> = Vec::new();
    for (x, y, _) in funde {
        let frei = |s: &Stern| (s.x - x as f32).hypot(s.y - y as f32) >= ABSTAND;
        if !sterne.iter().all(frei) {
            continue;
        }
        sterne.push(schwerpunkt(licht, breite, (x, y), himmel));
        if sterne.len() == HOECHSTENS {
            break;
        }
    }
    sterne
}

fn schwerpunkt(licht: &[f32], breite: usize, (x, y): (usize, usize), himmel: f32) -> Stern {
    let (mut summe, mut sx, mut sy) = (0f32, 0f32, 0f32);
    for (dy, zeile) in (0..=2 * UMKREIS).map(|d| (d, y + d - UMKREIS)) {
        for dx in 0..=2 * UMKREIS {
            let w = (licht[zeile * breite + x + dx - UMKREIS] - himmel).max(0.0);
            summe += w;
            sx += w * (dx as f32 - UMKREIS as f32);
            sy += w * (dy as f32 - UMKREIS as f32);
        }
    }
    let summe = summe.max(f32::MIN_POSITIVE);
    Stern { x: x as f32 + sx / summe, y: y as f32 + sy / summe, licht: summe }
}

#[cfg(test)]
pub mod pruefung {
    use super::*;

    /// Künstlicher Himmel mit runden Sternen auf ruhigem Grund
    pub fn himmel(breite: usize, hoehe: usize, sterne: &[(f32, f32, f32)]) -> Vec<f32> {
        (0..breite * hoehe)
            .map(|i| {
                let (x, y) = ((i % breite) as f32, (i / breite) as f32);
                let rauschen = ((i * 7919) % 13) as f32 / 13.0;
                100.0
                    + rauschen
                    + sterne
                        .iter()
                        .map(|(sx, sy, s)| s * (-((x - sx).powi(2) + (y - sy).powi(2)) / 4.5).exp())
                        .sum::<f32>()
            })
            .collect()
    }

    #[test]
    fn findet_sterne_auf_bruchteile_genau() {
        let gefunden = finden(&himmel(200, 100, &[(50.3, 40.7, 500.0), (150.0, 60.5, 900.0)]), 200);
        assert_eq!(gefunden.len(), 2);
        assert!(gefunden[0].licht > gefunden[1].licht);
        assert!((gefunden[0].x - 150.0).abs() < 0.1 && (gefunden[0].y - 60.5).abs() < 0.1, "{gefunden:?}");
        assert!((gefunden[1].x - 50.3).abs() < 0.1 && (gefunden[1].y - 40.7).abs() < 0.1, "{gefunden:?}");
    }

    #[test]
    fn heisse_pixel_sind_keine_sterne() {
        let mut licht = himmel(100, 100, &[]);
        licht[50 * 100 + 50] = 60_000.0;
        assert!(finden(&licht, 100).is_empty());
    }
}
