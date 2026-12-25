//! Zwei Aufnahmen desselben Himmels aufeinander ausrichten: verschieben, drehen und geringfügig vergrößern.

use super::sterne::Stern;
use crate::statistik::median;
use std::collections::HashMap;

/// Bildet (x, y) auf (a·x - b·y + dx, b·x + a·y + dy) ab.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lage {
    pub a: f32,
    pub b: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Lage {
    pub const GLEICH: Self = Self { a: 1.0, b: 0.0, dx: 0.0, dy: 0.0 };

    pub fn verschoben(dx: f32, dy: f32) -> Self {
        Self { dx, dy, ..Self::GLEICH }
    }

    #[inline]
    pub fn anwenden(&self, x: f32, y: f32) -> (f32, f32) {
        (self.a * x - self.b * y + self.dx, self.b * x + self.a * y + self.dy)
    }

    pub fn umgekehrt(&self) -> Self {
        let d = self.a * self.a + self.b * self.b;
        let (a, b) = (self.a / d, -self.b / d);
        Self { a, b, dx: -(a * self.dx - b * self.dy), dy: -(b * self.dx + a * self.dy) }
    }
}

/// So viele der hellsten Sterne stimmen über die grobe Verschiebung ab
const WAEHLER: usize = 40;
/// Feld der Abstimmung in Pixeln
const FELD: f32 = 12.0;
/// Weniger Paare belegen nichts
const MINDESTENS: usize = 5;
/// So stark darf sich die Vergrößerung zwischen zwei Aufnahmen höchstens unterscheiden
const VERGROESSERUNG: f32 = 0.01;

/// Sucht die Lage, die `sterne` auf `bezug` bringt. `None`, wenn es keine gibt, die genug Sterne trägt.
///
/// Jedes Paar aus beiden Listen schlägt seine Verschiebung vor, die häufigste gewinnt. Ein Satellit oder ein heller Stern
/// am Bildrand führt so nicht in die Irre. Danach wird mit engerem Umkreis nachgemessen, was auch die Drehung des Felds
/// erfasst.
pub fn suchen(sterne: &[Stern], bezug: &[Stern]) -> Option<Lage> {
    let mut lage = verschiebung(sterne, bezug)?;
    for umkreis in [24.0, 10.0, 4.0] {
        let paare = paaren(sterne, bezug, lage, umkreis);
        if paare.len() < MINDESTENS {
            return None;
        }
        lage = beste(&paare)?;
        let mut fehler: Vec<f32> = paare.iter().map(|p| abstand(lage, p)).collect();
        let grenze = (2.5 * median(&mut fehler)).max(0.5);
        let gute: Vec<_> = paare.into_iter().filter(|p| abstand(lage, p) <= grenze).collect();
        if gute.len() >= MINDESTENS {
            lage = beste(&gute)?;
        }
    }
    ((lage.a.hypot(lage.b) - 1.0).abs() < VERGROESSERUNG).then_some(lage)
}

type Paar = (Stern, Stern);

fn verschiebung(sterne: &[Stern], bezug: &[Stern]) -> Option<Lage> {
    let mut stimmen: HashMap<(i32, i32), u32> = HashMap::new();
    let paare =
        || sterne.iter().take(WAEHLER).flat_map(|s| bezug.iter().take(WAEHLER).map(move |b| (b.x - s.x, b.y - s.y)));
    for (dx, dy) in paare() {
        let (fx, fy) = ((dx / FELD).floor() as i32, (dy / FELD).floor() as i32);
        // Auch die Nachbarfelder, damit eine Verschiebung auf der Grenze nicht zerfällt
        for (nx, ny) in (-1..=1).flat_map(|i| (-1..=1).map(move |j| (fx + i, fy + j))) {
            *stimmen.entry((nx, ny)).or_default() += 1;
        }
    }
    let (&(fx, fy), _) =
        stimmen.iter().max_by_key(|(feld, n)| (**n, std::cmp::Reverse((feld.0.abs(), feld.1.abs(), **feld))))?;
    let (mx, my) = ((fx as f32 + 0.5) * FELD, (fy as f32 + 0.5) * FELD);
    let nah: Vec<_> = paare().filter(|(x, y)| (x - mx).abs() < 1.5 * FELD && (y - my).abs() < 1.5 * FELD).collect();
    let mut xs: Vec<f32> = nah.iter().map(|p| p.0).collect();
    let mut ys: Vec<f32> = nah.iter().map(|p| p.1).collect();
    Some(Lage::verschoben(median(&mut xs), median(&mut ys)))
}

fn paaren(sterne: &[Stern], bezug: &[Stern], lage: Lage, umkreis: f32) -> Vec<Paar> {
    sterne
        .iter()
        .filter_map(|&s| {
            let nah = |b: &Stern| abstand(lage, &(s, *b));
            let naechster = bezug.iter().min_by(|p, q| nah(p).total_cmp(&nah(q)))?;
            (nah(naechster) <= umkreis).then_some((s, *naechster))
        })
        .collect()
}

fn abstand(lage: Lage, (s, b): &Paar) -> f32 {
    let (x, y) = lage.anwenden(s.x, s.y);
    (x - b.x).hypot(y - b.y)
}

/// Kleinste Summe der Fehlerquadrate
fn beste(paare: &[Paar]) -> Option<Lage> {
    let n = paare.len() as f64;
    let mitte = |f: fn(&Paar) -> f32| paare.iter().map(|p| f(p) as f64).sum::<f64>() / n;
    let (sx, sy) = (mitte(|p| p.0.x), mitte(|p| p.0.y));
    let (bx, by) = (mitte(|p| p.1.x), mitte(|p| p.1.y));
    let (mut a, mut b, mut quadrate) = (0f64, 0f64, 0f64);
    for (s, z) in paare {
        let (x, y) = (s.x as f64 - sx, s.y as f64 - sy);
        let (u, v) = (z.x as f64 - bx, z.y as f64 - by);
        a += x * u + y * v;
        b += x * v - y * u;
        quadrate += x * x + y * y;
    }
    if quadrate < 1e-6 {
        return None;
    }
    let (a, b) = (a / quadrate, b / quadrate);
    Some(Lage { a: a as f32, b: b as f32, dx: (bx - a * sx + b * sy) as f32, dy: (by - b * sx - a * sy) as f32 })
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn feld() -> Vec<Stern> {
        (0..60)
            .map(|i| Stern { x: ((i * 7919) % 3800) as f32, y: ((i * 5237) % 2100) as f32, licht: 1000.0 - i as f32 })
            .collect()
    }

    fn versetzt(sterne: &[Stern], lage: Lage) -> Vec<Stern> {
        sterne
            .iter()
            .map(|s| {
                let (x, y) = lage.anwenden(s.x, s.y);
                Stern { x, y, ..*s }
            })
            .collect()
    }

    fn gleich(ist: Lage, soll: Lage) {
        for (x, y) in [(0.0, 0.0), (3800.0, 0.0), (0.0, 2100.0), (3800.0, 2100.0)] {
            let ((a, b), (c, d)) = (ist.anwenden(x, y), soll.anwenden(x, y));
            assert!((a - c).hypot(b - d) < 0.05, "{ist:?} statt {soll:?}");
        }
    }

    #[test]
    fn verschiebung_und_drehung() {
        let bezug = feld();
        for (grad, dx, dy) in [(0.0f32, 40.0, -25.0), (0.3, -120.0, 60.0), (-0.4, 0.0, 0.0)] {
            let w = grad.to_radians();
            let soll = Lage { a: w.cos(), b: w.sin(), dx, dy };
            gleich(suchen(&versetzt(&bezug, soll.umgekehrt()), &bezug).unwrap(), soll);
        }
    }

    #[test]
    fn ein_heller_satellit_stoert_nicht() {
        let bezug = feld();
        let soll = Lage::verschoben(15.0, 8.0);
        let mut sterne = versetzt(&bezug, soll.umgekehrt());
        sterne.insert(0, Stern { x: 3000.0, y: 100.0, licht: 1e6 });
        gleich(suchen(&sterne, &bezug).unwrap(), soll);
    }

    #[test]
    fn fremder_himmel_passt_nicht() {
        let fremd: Vec<Stern> = (0..60)
            .map(|i| Stern { x: ((i * 6101 + 77) % 3800) as f32, y: ((i * i * 31 + 5) % 2100) as f32, licht: 1.0 })
            .collect();
        assert_eq!(suchen(&fremd[..8], &feld()), None);
        assert_eq!(suchen(&[], &feld()), None);
    }

    #[test]
    fn hin_und_zurueck() {
        let lage = Lage { a: 0.99, b: 0.1, dx: 12.0, dy: -7.0 };
        let (x, y) = lage.anwenden(100.0, 200.0);
        let (x, y) = lage.umgekehrt().anwenden(x, y);
        assert!((x - 100.0).abs() < 1e-2 && (y - 200.0).abs() < 1e-2);
    }
}
