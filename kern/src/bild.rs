//! Lineares Bild in Fließkommazahlen, jeder Kanal für sich hintereinander, Zeilen von oben nach unten.

use rayon::prelude::*;

/// Farbe an einer Stelle des Sensors
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Farbe {
    Rot,
    Gruen,
    Blau,
}

/// Farbmuster des Sensors: die Farben des Felds von 2 x 2 Pixeln, zeilenweise
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Muster(pub [Farbe; 4]);

impl Muster {
    pub fn aus_text(text: &str) -> Option<Self> {
        let farben: Vec<Farbe> = text
            .trim()
            .chars()
            .map(|z| match z.to_ascii_uppercase() {
                'R' => Some(Farbe::Rot),
                'G' => Some(Farbe::Gruen),
                'B' => Some(Farbe::Blau),
                _ => None,
            })
            .collect::<Option<_>>()?;
        farben.try_into().ok().map(Self)
    }

    pub fn an(&self, x: usize, y: usize) -> Farbe {
        self.0[(y & 1) * 2 + (x & 1)]
    }
}

#[derive(Clone, Debug)]
pub struct FloatBild {
    pub breite: usize,
    pub hoehe: usize,
    /// 1 oder 3
    pub kanaele: usize,
    pub daten: Vec<f32>,
    /// Nur bei Rohbildern: Farbmuster des Sensors
    pub muster: Option<Muster>,
}

impl FloatBild {
    pub fn neu(breite: usize, hoehe: usize, kanaele: usize, daten: Vec<f32>) -> Self {
        assert!(kanaele == 1 || kanaele == 3, "ein Bild hat einen oder drei Kanäle");
        assert_eq!(daten.len(), breite * hoehe * kanaele, "Datenmenge passt nicht zur Größe");
        Self { breite, hoehe, kanaele, daten, muster: None }
    }

    pub fn flaeche(&self) -> usize {
        self.breite * self.hoehe
    }

    pub fn kanal(&self, k: usize) -> &[f32] {
        let n = self.flaeche();
        &self.daten[k * n..(k + 1) * n]
    }

    /// Kleinster und größter Wert; nicht darstellbare Zahlen zählen nicht mit.
    pub fn spanne(&self) -> (f32, f32) {
        let (lo, hi) = self
            .daten
            .par_chunks(1 << 16)
            .map(|teil| {
                teil.iter().filter(|w| w.is_finite()).fold((f32::MAX, f32::MIN), |(a, b), &w| (a.min(w), b.max(w)))
            })
            .reduce(|| (f32::MAX, f32::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
        if lo > hi {
            (0.0, 1.0)
        } else {
            (lo, hi)
        }
    }

    pub fn helligkeit(&self) -> Vec<f32> {
        if self.kanaele == 1 {
            return self.daten.clone();
        }
        let (r, g, b) = (self.kanal(0), self.kanal(1), self.kanal(2));
        (0..self.flaeche()).into_par_iter().map(|i| 0.2126 * r[i] + 0.7152 * g[i] + 0.0722 * b[i]).collect()
    }

    /// Verkleinert durch Mitteln ganzer Felder, bis die lange Kante höchstens `kante` misst.
    pub fn verkleinert(&self, kante: usize) -> FloatBild {
        let lang = self.breite.max(self.hoehe);
        if kante == 0 || lang <= kante {
            return self.clone();
        }
        let f = lang.div_ceil(kante);
        let (b, h) = (self.breite.div_ceil(f), self.hoehe.div_ceil(f));
        let mut daten = vec![0f32; b * h * self.kanaele];
        for k in 0..self.kanaele {
            let quelle = self.kanal(k);
            daten[k * b * h..(k + 1) * b * h].par_chunks_mut(b).enumerate().for_each(|(y, zeile)| {
                let ys = y * f..((y + 1) * f).min(self.hoehe);
                for (x, ziel) in zeile.iter_mut().enumerate() {
                    let xs = x * f..((x + 1) * f).min(self.breite);
                    let summe: f32 =
                        ys.clone().map(|q| quelle[q * self.breite..][xs.clone()].iter().sum::<f32>()).sum();
                    *ziel = summe / (ys.len() * xs.len()) as f32;
                }
            });
        }
        FloatBild::neu(b, h, self.kanaele, daten)
    }

    /// Schneidet die Mitte heraus; bei Rohbildern bleibt das Farbmuster in Phase.
    pub fn mitte(&self, breite: usize, hoehe: usize) -> Option<FloatBild> {
        if breite > self.breite || hoehe > self.hoehe {
            return None;
        }
        let (x0, y0) = (((self.breite - breite) / 2) & !1, ((self.hoehe - hoehe) / 2) & !1);
        let mut daten = Vec::with_capacity(breite * hoehe * self.kanaele);
        for k in 0..self.kanaele {
            let quelle = self.kanal(k);
            for y in y0..y0 + hoehe {
                daten.extend_from_slice(&quelle[y * self.breite + x0..][..breite]);
            }
        }
        Some(FloatBild { muster: self.muster, ..FloatBild::neu(breite, hoehe, self.kanaele, daten) })
    }

    /// Farbbild aus dem Farbmuster des Sensors, fehlende Farben aus den Nachbarn gemittelt.
    pub fn farbig(&self) -> FloatBild {
        let Some(muster) = self.muster.filter(|_| self.kanaele == 1) else { return self.clone() };
        let (b, h, n) = (self.breite, self.hoehe, self.flaeche());
        let m = &self.daten;
        // Am Rand wird gespiegelt statt geklemmt: So kommt jeder Nachbar aus einer Zeile oder Spalte der richtigen Farbe
        let sp = |i: isize, ende: usize| {
            let e = ende as isize - 1;
            (if i < 0 {
                -i
            } else if i > e {
                2 * e - i
            } else {
                i
            })
            .clamp(0, e) as usize
        };
        let mut daten = vec![0f32; n * 3];
        let (rot, rest) = daten.split_at_mut(n);
        let (gruen, blau) = rest.split_at_mut(n);
        rot.par_chunks_mut(b).zip(gruen.par_chunks_mut(b)).zip(blau.par_chunks_mut(b)).enumerate().for_each(
            |(y, ((rot, gruen), blau))| {
                let oben = &m[sp(y as isize - 1, h) * b..][..b];
                let hier = &m[y * b..][..b];
                let unten = &m[sp(y as isize + 1, h) * b..][..b];
                for x in 0..b {
                    let (l, r) = (sp(x as isize - 1, b), sp(x as isize + 1, b));
                    let quer = (hier[l] + hier[r]) * 0.5;
                    let hoch = (oben[x] + unten[x]) * 0.5;
                    let kreuz = (quer + hoch) * 0.5;
                    let ecken = (oben[l] + oben[r] + unten[l] + unten[r]) * 0.25;
                    (rot[x], gruen[x], blau[x]) = match muster.an(x, y) {
                        Farbe::Rot => (hier[x], kreuz, ecken),
                        Farbe::Blau => (ecken, kreuz, hier[x]),
                        Farbe::Gruen if muster.an(x + 1, y) == Farbe::Rot => (quer, hier[x], hoch),
                        Farbe::Gruen => (hoch, hier[x], quer),
                    };
                }
            },
        );
        FloatBild::neu(b, h, 3, daten)
    }
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn verkleinern_mittelt_und_rundet_auf() {
        let klein = FloatBild::neu(5, 2, 1, (0..10).map(|w| w as f32).collect()).verkleinert(3);
        assert_eq!((klein.breite, klein.hoehe), (3, 1));
        assert_eq!(klein.daten, vec![3.0, 5.0, 6.5]);
    }

    #[test]
    fn einfarbige_flaeche_bleibt_nach_dem_farbmuster_einfarbig() {
        let (b, h) = (8, 6);
        let muster = Muster::aus_text("RGGB").unwrap();
        let wert = |x, y| match muster.an(x, y) {
            Farbe::Rot => 100.0,
            Farbe::Gruen => 50.0,
            Farbe::Blau => 10.0,
        };
        let mut roh = FloatBild::neu(b, h, 1, (0..b * h).map(|i| wert(i % b, i / b)).collect());
        roh.muster = Some(muster);
        let farbig = roh.farbig();
        for (k, soll) in [100.0, 50.0, 10.0].into_iter().enumerate() {
            assert!(farbig.kanal(k).iter().all(|&w| w == soll), "Kanal {k}: {:?}", farbig.kanal(k));
        }
    }

    #[test]
    fn die_mitte_behaelt_das_farbmuster() {
        let mut roh = FloatBild::neu(10, 6, 1, (0..60).map(|w| w as f32).collect());
        roh.muster = Muster::aus_text("RGGB");
        let mitte = roh.mitte(4, 2).unwrap();
        assert_eq!(mitte.daten[0], 22.0, "Beginn auf gerader Zeile und Spalte");
        assert_eq!(mitte.muster, roh.muster);
        assert!(roh.mitte(12, 2).is_none());
    }
}
