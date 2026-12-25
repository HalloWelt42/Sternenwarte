//! Entwickeln: aus linearen Werten ein ansehnliches Bild machen. Jeder Kanal läuft durch Strecken, Tonwerte und Kurve;
//! das Ergebnis steht in einer [`Tafel`]. Ansicht und Export schlagen beide nur darin nach.

pub mod kurve;
pub mod strecken;

use crate::statistik::{median, stichprobe, streuung};
use crate::FloatBild;
use kurve::Kurve;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use strecken::Strecke;

/// Alle Einstellungen der Dunkelkammer für ein Bild
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Entwicklung {
    /// Hebt schwache Bereiche von selbst an
    pub strecken: bool,
    /// Macht das Licht der Sterne im Mittel weiß; der Sensor sieht Grün viel stärker als Rot und Blau
    pub weissabgleich: bool,
    /// Helligkeit, auf die der Himmelshintergrund dabei kommt
    pub hintergrund: f32,
    pub schwarz: f32,
    pub weiss: f32,
    /// Über 1 werden die Mitteltöne heller, darunter dunkler
    pub gamma: f32,
    /// Kräftigkeit der Farben; 1 lässt sie, wie sie sind
    pub farbe: f32,
    /// Punkte der Kurve, von links nach rechts
    pub kurve: Vec<[f32; 2]>,
}

impl Default for Entwicklung {
    fn default() -> Self {
        Self {
            strecken: true,
            weissabgleich: true,
            hintergrund: 0.25,
            schwarz: 0.0,
            weiss: 1.0,
            gamma: 1.0,
            farbe: 1.0,
            kurve: Kurve::gerade().punkte,
        }
    }
}

/// Vorgabe als Ausgangspunkt
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Stil {
    pub kennung: &'static str,
    pub name: &'static str,
    pub hinweis: &'static str,
    pub werte: Entwicklung,
}

pub fn stile() -> Vec<Stil> {
    let stil = |kennung: &'static str,
                name,
                hinweis,
                strecken,
                hintergrund,
                [schwarz, weiss, gamma, farbe]: [f32; 4],
                kurve: &[[f32; 2]]| {
        let werte = Entwicklung {
            strecken,
            weissabgleich: kennung != "linear",
            hintergrund,
            schwarz,
            weiss,
            gamma,
            farbe,
            kurve: kurve.to_vec(),
        };
        Stil { kennung, name, hinweis, werte }
    };
    const GERADE: &[[f32; 2]] = &[[0.0, 0.0], [1.0, 1.0]];
    vec![
        stil("linear", "Linear", "Die Rohdaten, wie der Sensor sie sieht", false, 0.25, [0.0, 1.0, 1.0, 1.0], GERADE),
        stil(
            "galaxie",
            "Galaxie",
            "Hebt die Spiralarme an und hält den hellen Kern",
            true,
            0.18,
            [0.01, 1.0, 1.0, 1.6],
            &[[0.0, 0.0], [0.25, 0.20], [0.75, 0.82], [1.0, 1.0]],
        ),
        stil(
            "nebel",
            "Nebel",
            "Holt schwache Gaswolken aus dem Hintergrund",
            true,
            0.32,
            [0.02, 1.0, 1.1, 1.8],
            &[[0.0, 0.0], [0.15, 0.18], [0.5, 0.60], [0.85, 0.93], [1.0, 1.0]],
        ),
        stil("sternhaufen", "Sterne", "Dunkler Himmel, klare Sterne", true, 0.12, [0.05, 1.0, 0.9, 1.4], GERADE),
        stil(
            "mond",
            "Mond",
            "Mehr Kontrast auf der Oberfläche, ohne Streckung",
            false,
            0.25,
            [0.02, 0.9, 1.2, 1.0],
            &[[0.0, 0.0], [0.3, 0.26], [0.7, 0.78], [1.0, 1.0]],
        ),
    ]
}

/// Was sich an einem Bild nie ändert und für jede Entwicklung gebraucht wird
#[derive(Clone, Debug)]
pub struct Grundwerte {
    pub von: f32,
    pub bis: f32,
    /// Median und Streuung je Kanal, auf 0 bis 1 bezogen
    himmel: Vec<(f32, f32)>,
    /// Verstärkung je Kanal für den Weißabgleich
    abgleich: Vec<f32>,
    /// Werte für die Verteilung unter der Kurve, auf 0 bis 1 bezogen
    proben: Vec<Vec<f32>>,
}

impl Grundwerte {
    pub fn von(bild: &FloatBild) -> Self {
        let (kleinster, bis) = bild.spanne();
        let mut proben: Vec<Vec<f32>> = (0..bild.kanaele).into_par_iter().map(|k| stichprobe(bild.kanal(k))).collect();
        let roh: Vec<(f32, f32)> = proben
            .par_iter()
            .map(|p| {
                let mut p: Vec<f32> = p.iter().copied().filter(|w| w.is_finite()).collect();
                let m = median(&mut p);
                (m, streuung(&p, m))
            })
            .collect();
        let abgleich = abgleich(&proben, &roh, bis);
        proben.iter_mut().for_each(|p| p.retain(|w| w.is_finite()));
        // Ein einzelner tiefer Ausreißer soll den Nullpunkt nicht verschieben
        let boden = roh.iter().map(|(m, s)| m - 12.0 * s.max(f32::EPSILON)).fold(f32::MAX, f32::min);
        let von = kleinster.max(boden).min(bis);
        let faktor = if bis > von { 1.0 / (bis - von) } else { 1.0 };
        proben.iter_mut().flatten().for_each(|w| *w = ((*w - von) * faktor).clamp(0.0, 1.0));
        Self { von, bis, himmel: roh.iter().map(|(m, s)| ((m - von) * faktor, s * faktor)).collect(), abgleich, proben }
    }
}

/// Verstärkt die schwächeren Farben, bis das helle Licht über dem Himmel im Mittel weiß ist. Volle Pixel zählen nicht,
/// ihre Farbe ist verloren.
fn abgleich(proben: &[Vec<f32>], himmel: &[(f32, f32)], bis: f32) -> Vec<f32> {
    let keiner = vec![1.0; proben.len()];
    if proben.len() < 3 {
        return keiner;
    }
    let (mut summen, mut anzahl) = (vec![0f64; proben.len()], 0);
    for i in 0..proben[0].len() {
        let farben = || proben.iter().map(|p| p[i]);
        let abstand: f32 = farben().zip(himmel).map(|(w, (m, s))| (w - m) / s.max(f32::EPSILON)).sum();
        if farben().all(|w| w < 0.8 * bis) && abstand > 24.0 {
            anzahl += 1;
            summen.iter_mut().zip(farben()).zip(himmel).for_each(|((s, w), (m, _))| *s += (w - m) as f64);
        }
    }
    let staerkste = summen.iter().copied().fold(0.0, f64::max);
    if anzahl < 100 || summen.iter().any(|s| *s <= 0.0) {
        return keiner;
    }
    summen.iter().map(|s| (staerkste / s).min(4.0) as f32).collect()
}

/// Einträge je Kanal
pub const TAFEL: usize = 4096;
/// Einträge der Verteilung unter der Kurve
const VERTEILUNG: usize = 128;

/// Stelle in der Tafel zu einem Wert von 0 bis 1. Der Himmel liegt oft im untersten Prozent; die vierte Wurzel gibt ihm
/// genug Einträge, damit keine Stufen zu sehen sind. Die Ansicht rechnet genauso (oberflaeche/src/lib/bildflaeche.ts).
fn stelle(wert: f32) -> f32 {
    wert.clamp(0.0, 1.0).sqrt().sqrt() * (TAFEL - 1) as f32
}

/// Fertige Zuordnung von linearen Werten zu Helligkeiten auf dem Schirm, je Kanal
pub struct Tafel {
    pub von: f32,
    pub bis: f32,
    pub werte: Vec<Vec<f32>>,
    pub farbe: f32,
    /// Wie die Helligkeiten vor der Kurve verteilt sind, höchster Wert 1
    pub verteilung: Vec<f32>,
}

impl Tafel {
    pub fn neu(grund: &Grundwerte, e: &Entwicklung) -> Self {
        let kurve = Kurve::neu(&e.kurve);
        // Mit Weißabgleich bekommen alle Farben dieselbe Streckung, sonst verlöre das Weiß sich wieder
        let dunkelster = grund.himmel.iter().map(|h| h.0).fold(1.0, f32::min);
        let gemeinsam = grund.himmel.iter().zip(&grund.abgleich).map(|(h, g)| h.1 * g).sum::<f32>()
            / grund.himmel.len().max(1) as f32;
        let vor_der_kurve: Vec<Box<dyn Fn(f32) -> f32 + Sync>> = grund
            .himmel
            .iter()
            .zip(&grund.abgleich)
            .map(|(&(m, s), &g)| {
                let (g, boden, rauschen) = if e.weissabgleich { (g, dunkelster, gemeinsam) } else { (1.0, m, s) };
                let strecke =
                    if e.strecken { Strecke::selbst(boden, rauschen, e.hintergrund) } else { Strecke::keine() };
                let (schwarz, spanne, hoch) = (e.schwarz, (e.weiss - e.schwarz).max(1e-6), 1.0 / e.gamma.max(1e-6));
                Box::new(move |x| {
                    ((strecke.anwenden(boden + (x - m) * g) - schwarz) / spanne).clamp(0.0, 1.0).powf(hoch)
                }) as Box<dyn Fn(f32) -> f32 + Sync>
            })
            .collect();
        let werte = vor_der_kurve
            .iter()
            .map(|f| (0..TAFEL).map(|i| kurve.an(f((i as f32 / (TAFEL - 1) as f32).powi(4)))).collect())
            .collect();
        let mut zaehler = [0u32; VERTEILUNG];
        for (f, proben) in vor_der_kurve.iter().zip(&grund.proben) {
            for &w in proben.iter().step_by(4) {
                zaehler[(f(w) * (VERTEILUNG - 1) as f32).round() as usize] += 1;
            }
        }
        // Ganz schwarze und ganz weiße Stellen sind oft viele; sie sollen den Rest nicht flach drücken
        let hoechster = zaehler[1..VERTEILUNG - 1].iter().copied().max().unwrap_or(0).max(1) as f32;
        let verteilung = zaehler.iter().map(|&z| (z as f32 / hoechster).min(1.0)).collect();
        Self { von: grund.von, bis: grund.bis, werte, farbe: e.farbe, verteilung }
    }

    /// Helligkeit auf dem Schirm (0 bis 1)
    #[inline]
    pub fn an(&self, kanal: usize, wert: f32) -> f32 {
        let s = stelle((wert - self.von) / (self.bis - self.von).max(f32::MIN_POSITIVE));
        let i = (s as usize).min(TAFEL - 2);
        let t = &self.werte[kanal];
        t[i] + (t[i + 1] - t[i]) * (s - i as f32)
    }

    /// Fertige Farbe eines Pixels (0 bis 1); graue Bilder geben dreimal denselben Wert
    #[inline]
    pub fn farben(&self, bild: &FloatBild, pixel: usize) -> [f32; 3] {
        let n = bild.flaeche();
        if bild.kanaele < 3 {
            return [self.an(0, bild.daten[pixel]); 3];
        }
        let f: [f32; 3] = std::array::from_fn(|k| self.an(k, bild.daten[k * n + pixel]));
        let licht = 0.2126 * f[0] + 0.7152 * f[1] + 0.0722 * f[2];
        f.map(|w| (licht + (w - licht) * self.farbe).clamp(0.0, 1.0))
    }

    /// Anteil der Pixel, bei denen eine Farbe ganz am oberen Rand steht
    pub fn ueberbelichtet(&self, bild: &FloatBild) -> f64 {
        let n = bild.flaeche();
        let voll = (0..n)
            .into_par_iter()
            .with_min_len(1 << 14)
            .filter(|&i| self.farben(bild, i).iter().any(|w| *w >= WEISS))
            .count();
        voll as f64 / n.max(1) as f64
    }
}

/// Ab hier zeigt der Schirm volles Weiß
pub const WEISS: f32 = 254.5 / 255.0;

#[cfg(test)]
mod pruefung {
    use super::*;

    /// Dunkler Himmel mit leichtem Rauschen und einem hellen Stern
    fn himmel() -> FloatBild {
        let mut daten: Vec<f32> = (0..10_000).map(|i| 100.0 + ((i * 7919) % 21) as f32 - 10.0).collect();
        daten[5000] = 60_000.0;
        FloatBild::neu(100, 100, 1, daten)
    }

    #[test]
    fn der_hintergrund_landet_auf_der_gewuenschten_helligkeit() {
        let grund = Grundwerte::von(&himmel());
        for ziel in [0.1, 0.25, 0.5] {
            let tafel = Tafel::neu(&grund, &Entwicklung { hintergrund: ziel, ..Default::default() });
            assert!((tafel.an(0, 100.0) - ziel).abs() < 0.01, "{ziel}: {}", tafel.an(0, 100.0));
        }
    }

    #[test]
    fn dunkle_werte_bleiben_unterscheidbar() {
        let tafel = Tafel::neu(&Grundwerte::von(&himmel()), &Entwicklung::default());
        let stufen: std::collections::BTreeSet<u8> =
            (90..=110).map(|w| (tafel.an(0, w as f32) * 255.0).round() as u8).collect();
        assert!(stufen.len() >= 18, "nur {} Helligkeiten für 21 Werte", stufen.len());
    }

    #[test]
    fn ohne_alles_bleibt_es_linear() {
        let bild = himmel();
        let grund = Grundwerte::von(&bild);
        let tafel = Tafel::neu(&grund, &stile()[0].werte);
        for w in [500.0, 5_000.0, 30_000.0] {
            assert!((tafel.an(0, w) - (w - grund.von) / (grund.bis - grund.von)).abs() < 1e-3);
        }
    }

    #[test]
    fn gruenes_mondlicht_wird_grau() {
        // Je Pixel ein Grau, das der Sensor in Grün doppelt so stark sieht wie in Rot
        let grau = |i: usize| if i % 100 < 30 { 200.0 + (i % 7) as f32 * 40.0 } else { 0.0 };
        let kanal = |f: f32| (0..10_000).map(move |i| 50.0 + (i % 3) as f32 + f * grau(i));
        let bild = FloatBild::neu(100, 100, 3, kanal(1.0).chain(kanal(2.0)).chain(kanal(1.3)).collect());
        let grund = Grundwerte::von(&bild);
        let farbe = |e: &Entwicklung| [0, 1, 2].map(|k| Tafel::neu(&grund, e).an(k, bild.kanal(k)[3]));
        let [r, g, b] = farbe(&stile()[4].werte);
        assert!((r - g).abs() < 0.02 && (b - g).abs() < 0.02, "{r} {g} {b}");
        let [r, g, _] = farbe(&stile()[0].werte);
        assert!(g > 1.5 * r, "linear bleibt, wie es ist");
    }

    #[test]
    fn ueberbelichtet_zaehlt_nur_volle_pixel() {
        let bild = himmel();
        let grund = Grundwerte::von(&bild);
        assert_eq!(Tafel::neu(&grund, &Entwicklung::default()).ueberbelichtet(&bild), 1.0 / 10_000.0);
        let hell = Entwicklung { weiss: 0.05, ..Default::default() };
        assert!(Tafel::neu(&grund, &hell).ueberbelichtet(&bild) > 0.9);
    }

    #[test]
    fn leere_und_einfarbige_bilder_brechen_nichts() {
        for daten in [vec![0.0; 16], vec![7.0; 16], vec![f32::NAN; 16]] {
            let bild = FloatBild::neu(4, 4, 1, daten);
            let tafel = Tafel::neu(&Grundwerte::von(&bild), &Entwicklung::default());
            assert!(tafel.werte[0].iter().all(|w| w.is_finite()));
        }
    }
}
