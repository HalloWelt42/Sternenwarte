//! Lichtsammler: viele kurze Aufnahmen zu einer rauscharmen verrechnen.
//!
//! Deep-Sky-Bilder werden an ihren Sternen ausgerichtet und gemittelt, auf Wunsch ohne Ausreißer wie Satelliten. Bei Mond
//! und Planeten zählt die ruhige Luft: Nur die schärfsten Bilder kommen in den Stapel, ausgerichtet am Schwerpunkt des
//! Lichts.

pub mod ausrichten;
pub mod kalibrieren;
pub mod sterne;

use crate::ordner::Aufnahme;
use crate::statistik::{median, stichprobe, streuung};
use crate::{Ergebnis, Fehler, FloatBild, Steuerung};
use ausrichten::Lage;
use kalibrieren::{Kalibrierung, Vorlage};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Verfahren {
    /// Mittelwert ohne Ausreißer
    Sigma,
    Mittelwert,
    /// Nur die schärfsten Bilder, für Mond und Planeten
    Schaerfste,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Stapelwahl {
    pub verfahren: Verfahren,
    pub dunkelbild: bool,
    pub flat: bool,
    /// Wie viele Streuungen ein Wert abweichen darf (nur Sigma)
    pub kappa: f32,
    /// Anteil der schärfsten Bilder, 0 bis 1 (nur Schärfste)
    pub anteil: f32,
    /// Nur so viele Einzelbilder vom Anfang benutzen
    pub hoechstens: Option<u32>,
}

/// Womit und mit welchem Erfolg gestapelt wurde
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Beleg {
    pub wahl: Stapelwahl,
    pub verwendet: u32,
    pub von: u32,
    /// Bilder, die sich nicht lesen oder ausrichten ließen
    pub ausgelassen: Vec<Ausgelassen>,
    pub dunkelbild: Option<Vorlage>,
    pub flat: Option<Vorlage>,
    /// Rauschen des Hintergrunds in einem Einzelbild und im Stapel
    pub rauschen_einzeln: f32,
    pub rauschen_stapel: f32,
    pub sekunden: f32,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Ausgelassen {
    pub datei: String,
    pub grund: String,
}

pub struct Stapel {
    pub bild: FloatBild,
    pub beleg: Beleg,
}

pub fn stapeln(aufnahme: &Aufnahme, wahl: &Stapelwahl, steuerung: &Steuerung) -> Ergebnis<Stapel> {
    let beginn = Instant::now();
    let mut bilder = aufnahme.einzelbilder();
    if let Some(n) = wahl.hoechstens {
        bilder.truncate(n.max(1) as usize);
    }
    let erstes = bilder.first().ok_or_else(|| Fehler::inhalt("In diesem Ordner liegen keine Einzelbilder"))?;
    steuerung.weiter("Kalibrierbilder", 0.0)?;
    let kopf = crate::lesen::fits::kopf(erstes)?;
    let k = Kalibrierung::suchen(aufnahme, (kopf.breite, kopf.hoehe), wahl.dunkelbild, wahl.flat);
    let mut lauf = Lauf { k: &k, steuerung, ausgelassen: Vec::new() };
    let (bild, verwendet, rauschen_einzeln) = match wahl.verfahren {
        Verfahren::Schaerfste => lauf.schaerfste(&bilder, wahl.anteil)?,
        Verfahren::Sigma => lauf.sterne(&bilder, Some(wahl.kappa))?,
        Verfahren::Mittelwert => lauf.sterne(&bilder, None)?,
    };
    let beleg = Beleg {
        wahl: wahl.clone(),
        verwendet: verwendet as u32,
        von: bilder.len() as u32,
        ausgelassen: lauf.ausgelassen,
        rauschen_einzeln,
        rauschen_stapel: rauschen(&bild),
        sekunden: beginn.elapsed().as_secs_f32(),
        dunkelbild: k.dunkel,
        flat: k.flat,
    };
    Ok(Stapel { bild, beleg })
}

/// Rauschen aus den Unterschieden nah beieinanderliegender Punkte. Verläufe und Nebel ändern sich auf so kurzer Strecke
/// kaum, Sterne fallen als Ausreißer heraus.
pub fn rauschen(bild: &FloatBild) -> f32 {
    const WEITE: usize = 8;
    let licht = bild.helligkeit();
    let unterschiede: Vec<f32> = licht
        .chunks_exact(bild.breite)
        .flat_map(|z| z.iter().zip(z.iter().skip(WEITE)).map(|(a, b)| (a - b) * std::f32::consts::FRAC_1_SQRT_2))
        .collect();
    let mut probe = stichprobe(&unterschiede);
    let m = median(&mut probe);
    streuung(&probe, m)
}

/// Laufende Statistik eines Pixels nach Welford: bleibt auch bei großen Werten genau.
#[derive(Clone, Copy, Default)]
struct Zelle {
    anzahl: f32,
    mittel: [f32; 3],
    /// Summe der quadrierten Abweichungen
    quadrate: [f32; 3],
}

impl Zelle {
    fn dazu(&mut self, farben: [f32; 3]) {
        self.anzahl += 1.0;
        for ((m, q), w) in self.mittel.iter_mut().zip(&mut self.quadrate).zip(farben) {
            let vorher = w - *m;
            *m += vorher / self.anzahl;
            *q += vorher * (w - *m);
        }
    }

    /// Ob ein Wert zu den übrigen dieses Pixels passt. Er selbst bleibt dabei außen vor, sonst verdeckte ein greller
    /// Ausreißer sich bei wenigen Bildern selbst.
    fn passt(&self, k: usize, wert: f32, kappa: f32, mindest_streuung: f32) -> bool {
        if self.anzahl < 4.0 {
            return true;
        }
        let n = self.anzahl;
        let rest = n - 1.0;
        let abweichung = wert - self.mittel[k];
        let quadrate = (self.quadrate[k] - abweichung * abweichung * n / rest).max(0.0);
        let streuung = (quadrate / (rest - 1.0)).sqrt().max(mindest_streuung);
        (abweichung * n / rest).abs() <= kappa * streuung
    }
}

#[derive(Clone, Copy, Default)]
struct Summe {
    farben: [f32; 3],
    gewicht: [f32; 3],
}

/// Das erste brauchbare Bild; alle anderen richten sich danach
struct Bezug {
    sterne: Vec<sterne::Stern>,
    masse: (usize, usize),
    himmel: [f32; 3],
    rauschen: f32,
}

fn himmel(bild: &FloatBild) -> [f32; 3] {
    std::array::from_fn(|k| median(&mut stichprobe(bild.kanal(k))))
}

struct Lauf<'a> {
    k: &'a Kalibrierung,
    steuerung: &'a Steuerung<'a>,
    ausgelassen: Vec<Ausgelassen>,
}

impl Lauf<'_> {
    fn auslassen(&mut self, pfad: &Path, grund: impl ToString) {
        let datei = pfad.file_name().unwrap_or_default().to_string_lossy().into_owned();
        self.ausgelassen.push(Ausgelassen { datei, grund: grund.to_string() });
    }

    /// Liest ein Einzelbild; ein kaputtes wird vermerkt und ausgelassen.
    fn lesen(&mut self, pfad: &Path, masse: Option<(usize, usize)>) -> Option<FloatBild> {
        match self.k.einzelbild(pfad) {
            Ok(bild) if masse.is_none_or(|m| m == (bild.breite, bild.hoehe)) => return Some(bild),
            Ok(_) => self.auslassen(pfad, "hat eine andere Größe"),
            Err(fehler) => self.auslassen(pfad, fehler),
        }
        None
    }

    fn sterne(&mut self, bilder: &[PathBuf], kappa: Option<f32>) -> Ergebnis<(FloatBild, usize, f32)> {
        let schritte = bilder.len() as f64 * if kappa.is_some() { 2.0 } else { 1.0 };
        let mut bezug: Option<Bezug> = None;
        let mut zellen: Vec<Zelle> = Vec::new();
        let mut plan: Vec<(&PathBuf, Lage, [f32; 3], f32)> = Vec::new();
        for (i, pfad) in bilder.iter().enumerate() {
            self.steuerung.weiter(&format!("Ausrichten {} von {}", i + 1, bilder.len()), i as f64 / schritte)?;
            let Some(bild) = self.lesen(pfad, bezug.as_ref().map(|b| b.masse)) else { continue };
            let gefunden = sterne::finden(&bild.helligkeit(), bild.breite);
            let lage = match &bezug {
                None => Some(Lage::GLEICH),
                Some(b) => ausrichten::suchen(&gefunden, &b.sterne),
            };
            let Some(lage) = lage else {
                self.auslassen(pfad, "passt nicht zum ersten Bild");
                continue;
            };
            // Mondlicht und Dunst hellen den Himmel von Bild zu Bild verschieden auf
            let himmel = himmel(&bild);
            let ausgleich = bezug.as_ref().map_or([0.0; 3], |b| std::array::from_fn(|k| b.himmel[k] - himmel[k]));
            // Klare Bilder zeigen mehr Sterne und zählen mehr
            plan.push((pfad, lage, ausgleich, (gefunden.len().max(1) as f32).sqrt()));
            if bezug.is_none() {
                zellen = vec![Zelle::default(); bild.flaeche()];
                let masse = (bild.breite, bild.hoehe);
                bezug = Some(Bezug { sterne: gefunden, masse, himmel, rauschen: rauschen(&bild) });
            }
            ueberlagern(&bild, lage, &mut zellen, |zelle, f| zelle.dazu(std::array::from_fn(|k| f[k] + ausgleich[k])));
        }
        let Bezug { masse: (b, h), rauschen: einzeln, .. } =
            bezug.ok_or_else(|| Fehler::inhalt("Keines der Einzelbilder ließ sich lesen"))?;
        let Some(kappa) = kappa else {
            return Ok((zusammensetzen(b, h, &zellen, |z, k| z.mittel[k]), plan.len(), einzeln));
        };

        // Bei wenigen Bildern liegen die übrigen Werte manchmal zufällig dicht beieinander; mit einer Mindeststreuung
        // fallen dann keine guten Werte heraus.
        let mindest: [f32; 3] = std::array::from_fn(|k| {
            let mut probe: Vec<f32> = zellen
                .iter()
                .step_by((zellen.len() / 50_000).max(1) | 1)
                .filter(|z| z.anzahl > 1.0)
                .map(|z| (z.quadrate[k] / (z.anzahl - 1.0)).sqrt())
                .collect();
            0.7 * median(&mut probe)
        });
        let mut summen = vec![Summe::default(); zellen.len()];
        let anzahl = plan.len();
        for (i, (pfad, lage, ausgleich, gewicht)) in plan.into_iter().enumerate() {
            let anteil = (bilder.len() + i) as f64 / schritte;
            self.steuerung.weiter(&format!("Verrechnen {} von {anzahl}", i + 1), anteil)?;
            let Some(bild) = self.lesen(pfad, Some((b, h))) else { continue };
            let zellen = &zellen;
            ueberlagern_mit(&bild, lage, &mut summen, zellen, |summe, zelle, farben| {
                for k in 0..3 {
                    let wert = farben[k] + ausgleich[k];
                    if zelle.passt(k, wert, kappa, mindest[k]) {
                        summe.farben[k] += gewicht * wert;
                        summe.gewicht[k] += gewicht;
                    }
                }
            });
        }
        let n = b * h;
        let mut daten = vec![0f32; n * 3];
        daten.par_chunks_mut(n).enumerate().for_each(|(k, kanal)| {
            for ((ziel, s), z) in kanal.iter_mut().zip(&summen).zip(&zellen) {
                *ziel = if s.gewicht[k] > 0.0 { s.farben[k] / s.gewicht[k] } else { z.mittel[k] };
            }
        });
        Ok((FloatBild::neu(b, h, 3, daten), anzahl, einzeln))
    }

    fn schaerfste(&mut self, bilder: &[PathBuf], anteil: f32) -> Ergebnis<(FloatBild, usize, f32)> {
        struct Guete<'a> {
            pfad: &'a PathBuf,
            schaerfe: f64,
            mitte: (f32, f32),
            masse: (usize, usize),
        }
        let (k, steuerung) = (self.k, self.steuerung);
        let fertig = AtomicUsize::new(0);
        let geprueft: Vec<Result<Guete, (&PathBuf, Fehler)>> = bilder
            .par_iter()
            .map(|pfad| {
                let i = fertig.fetch_add(1, Ordering::Relaxed);
                let stand = i as f64 / bilder.len() as f64 * 0.75;
                steuerung
                    .weiter(&format!("Schärfe messen {} von {}", i + 1, bilder.len()), stand)
                    .map_err(|e| (pfad, e))?;
                let bild = k.einzelbild(pfad).map_err(|e| (pfad, e))?;
                let licht = bild.helligkeit();
                let masse = (bild.breite, bild.hoehe);
                Ok(Guete { pfad, schaerfe: schaerfe(&licht, masse.0), mitte: lichtmitte(&licht, masse.0), masse })
            })
            .collect();
        steuerung.pruefen()?;
        let mut gute = Vec::new();
        for ergebnis in geprueft {
            match ergebnis {
                Ok(g) => gute.push(g),
                Err((pfad, fehler)) => self.auslassen(pfad, fehler),
            }
        }
        gute.sort_by(|a, b| b.schaerfe.total_cmp(&a.schaerfe));
        let bestes = gute.first().ok_or_else(|| Fehler::inhalt("Keines der Einzelbilder ließ sich lesen"))?;
        let ((b, h), (mx, my)) = (bestes.masse, bestes.mitte);
        gute.retain(|g| g.masse == (b, h));
        gute.truncate(((gute.len() as f32 * anteil.clamp(0.0, 1.0)).round() as usize).max(1));
        let mut zellen = vec![Zelle::default(); b * h];
        let mut einzeln = 0.0;
        for (i, g) in gute.iter().enumerate() {
            let stand = 0.75 + 0.25 * i as f64 / gute.len() as f64;
            steuerung.weiter(&format!("Verrechnen {} von {}", i + 1, gute.len()), stand)?;
            let bild = k.einzelbild(g.pfad)?;
            if i == 0 {
                einzeln = rauschen(&bild);
            }
            let lage = Lage::verschoben(mx - g.mitte.0, my - g.mitte.1);
            ueberlagern(&bild, lage, &mut zellen, |zelle, farben| zelle.dazu(farben));
        }
        Ok((zusammensetzen(b, h, &zellen, |z, k| z.mittel[k]), gute.len(), einzeln))
    }
}

fn zusammensetzen<T: Sync>(b: usize, h: usize, zellen: &[T], wert: impl Fn(&T, usize) -> f32 + Sync) -> FloatBild {
    let n = b * h;
    FloatBild::neu(b, h, 3, (0..3 * n).into_par_iter().map(|i| wert(&zellen[i % n], i / n)).collect())
}

fn ueberlagern<T: Send>(bild: &FloatBild, lage: Lage, ziel: &mut [T], tun: impl Fn(&mut T, [f32; 3]) + Sync) {
    let leer = vec![(); ziel.len()];
    ueberlagern_mit(bild, lage, ziel, &leer, |z, _, farben| tun(z, farben));
}

/// Legt ein Farbbild in seiner Lage über das Ziel und reicht jedem getroffenen Punkt die Farben, zwischen den vier
/// nächsten Pixeln gemittelt. Punkte außerhalb des Bildes bleiben unberührt.
fn ueberlagern_mit<T: Send, U: Sync>(
    bild: &FloatBild,
    lage: Lage,
    ziel: &mut [T],
    dazu: &[U],
    tun: impl Fn(&mut T, &U, [f32; 3]) + Sync,
) {
    let (b, h) = (bild.breite, bild.hoehe);
    let kanaele = [bild.kanal(0), bild.kanal(1), bild.kanal(2)];
    let zurueck = lage.umgekehrt();
    let genau = lage == Lage::GLEICH;
    ziel.par_chunks_mut(b).zip(dazu.par_chunks(b)).enumerate().for_each(|(y, (zeile, daneben))| {
        for (x, (punkt, neben)) in zeile.iter_mut().zip(daneben).enumerate() {
            if genau {
                tun(punkt, neben, kanaele.map(|k| k[y * b + x]));
                continue;
            }
            let (qx, qy) = zurueck.anwenden(x as f32, y as f32);
            if !(qx >= 0.0 && qy >= 0.0 && qx <= (b - 1) as f32 && qy <= (h - 1) as f32) {
                continue;
            }
            let (x0, y0) = (qx as usize, qy as usize);
            let (x1, y1) = ((x0 + 1).min(b - 1), (y0 + 1).min(h - 1));
            let (fx, fy) = (qx - x0 as f32, qy - y0 as f32);
            let farben = kanaele.map(|k| {
                let oben = k[y0 * b + x0] * (1.0 - fx) + k[y0 * b + x1] * fx;
                let unten = k[y1 * b + x0] * (1.0 - fx) + k[y1 * b + x1] * fx;
                oben * (1.0 - fy) + unten * fy
            });
            tun(punkt, neben, farben);
        }
    });
}

/// Streuung der zweiten Ableitung: je mehr feine Einzelheiten, desto größer
fn schaerfe(licht: &[f32], b: usize) -> f64 {
    let h = licht.len() / b;
    let (mut summe, mut quadrate, mut n) = (0f64, 0f64, 0f64);
    for y in (1..h.saturating_sub(1)).step_by(2) {
        for i in (y * b + 1..(y + 1) * b - 1).step_by(2) {
            let l = (4.0 * licht[i] - licht[i - 1] - licht[i + 1] - licht[i - b] - licht[i + b]) as f64;
            summe += l;
            quadrate += l * l;
            n += 1.0;
        }
    }
    if n == 0.0 {
        return 0.0;
    }
    quadrate / n - (summe / n).powi(2)
}

/// Schwerpunkt des hellen Lichts über dem Himmel
fn lichtmitte(licht: &[f32], b: usize) -> (f32, f32) {
    let mut probe = stichprobe(licht);
    let himmel = median(&mut probe);
    let schwelle = himmel + 8.0 * streuung(&probe, himmel).max(1e-3);
    let (mut summe, mut sx, mut sy) = (0f64, 0f64, 0f64);
    for (y, zeile) in licht.chunks_exact(b).enumerate() {
        for (x, w) in zeile.iter().enumerate().filter(|(_, w)| **w > schwelle) {
            let w = (w - schwelle) as f64;
            summe += w;
            sx += w * x as f64;
            sy += w * y as f64;
        }
    }
    if summe <= 0.0 {
        return (b as f32 / 2.0, (licht.len() / b) as f32 / 2.0);
    }
    ((sx / summe) as f32, (sy / summe) as f32)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn zelle(werte: &[f32]) -> Zelle {
        let mut z = Zelle::default();
        werte.iter().for_each(|&w| z.dazu([w; 3]));
        z
    }

    #[test]
    fn laufende_statistik_stimmt() {
        let z = zelle(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]);
        assert!((z.mittel[0] - 5.0).abs() < 1e-6 && (z.quadrate[0] - 32.0).abs() < 1e-4);
    }

    #[test]
    fn ein_satellit_faellt_schon_bei_wenigen_bildern_heraus() {
        let werte = [100.0, 102.0, 98.0, 101.0, 99.0, 100.0, 5000.0];
        let z = zelle(&werte);
        let gut: Vec<bool> = werte.iter().map(|&w| z.passt(0, w, 2.5, 1.0)).collect();
        assert_eq!(gut, [true, true, true, true, true, true, false]);
    }

    #[test]
    fn mittelwert_senkt_das_rauschen_um_die_wurzel() {
        let mut stand = 1u32;
        let mut zufall = || {
            stand = stand.wrapping_mul(1664525).wrapping_add(1013904223);
            (stand >> 8) as f32 / 16_777_216.0
        };
        let mut bild = || FloatBild::neu(200, 200, 3, (0..120_000).map(|_| 100.0 + 10.0 * zufall()).collect());
        let mut zellen = vec![Zelle::default(); 40_000];
        let einzeln = rauschen(&bild());
        (0..16).for_each(|_| ueberlagern(&bild(), Lage::GLEICH, &mut zellen, |z, f| z.dazu(f)));
        let verhaeltnis = einzeln / rauschen(&zusammensetzen(200, 200, &zellen, |z, k| z.mittel[k]));
        assert!((verhaeltnis - 4.0).abs() < 0.35, "{verhaeltnis}");
    }

    #[test]
    fn verschieben_trifft_auf_bruchteile() {
        let bild = FloatBild::neu(4, 1, 3, [0.0, 10.0, 20.0, 30.0].repeat(3));
        let mut ziel = vec![f32::NAN; 4];
        ueberlagern(&bild, Lage::verschoben(0.5, 0.0), &mut ziel, |z, f| *z = f[0]);
        assert!(ziel[0].is_nan(), "außerhalb des Bildes bleibt der Punkt unberührt");
        assert_eq!(ziel[1..], [5.0, 15.0, 25.0]);
    }
}
