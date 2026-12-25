//! Panorama aus dem Kachelraster des Teleskops. Die Kacheln überlappen um etwa ein Fünftel; wie genau, wird an jedem
//! Nachbarpaar gemessen. Wo es nichts zu erkennen gibt, etwa am dunklen Himmel, gilt der übliche Abstand.

use crate::ordner::{beginn, unterordner};
use crate::{Ergebnis, Fehler, FloatBild, Steuerung};
use image::RgbImage;
use rayon::prelude::*;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Abstand zweier Kacheln als Anteil ihrer Größe (an den Aufnahmen des Teleskops gemessen)
const SCHRITT: f64 = 0.802;
/// So weit darf eine Kachel davon abweichen, als Anteil ihrer Breite
const SPIEL: f64 = 0.02;
/// Ab dieser Ähnlichkeit gilt eine Messung
const AEHNLICH: f64 = 0.55;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Panorama {
    pub kennung: String,
    pub ordner: PathBuf,
    pub zeilen: u32,
    pub spalten: u32,
    pub kacheln: u32,
    pub beginn: String,
    pub vorschau: Option<PathBuf>,
}

struct Kachel {
    zeile: usize,
    spalte: usize,
    pfad: PathBuf,
}

fn kacheln(ordner: &Path) -> Vec<Kachel> {
    let mut alle: Vec<Kachel> = std::fs::read_dir(ordner)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let pfad = e.path();
            pfad.extension().filter(|x| x.eq_ignore_ascii_case("jpg"))?;
            let (zeile, spalte) = pfad.file_stem()?.to_str()?.split_once('_')?;
            Some(Kachel { zeile: zeile.parse().ok()?, spalte: spalte.parse().ok()?, pfad })
        })
        .collect();
    alle.sort_by_key(|k| (k.zeile, k.spalte));
    alle
}

impl Panorama {
    /// `None`, wenn in dem Ordner keine Kacheln liegen
    pub fn lesen(ordner: &Path) -> Option<Self> {
        let alle = kacheln(ordner);
        let kennung = ordner.file_name()?.to_string_lossy().into_owned();
        Some(Self {
            zeilen: alle.iter().map(|k| k.zeile).max()? as u32 + 1,
            spalten: alle.iter().map(|k| k.spalte).max()? as u32 + 1,
            kacheln: alle.len() as u32,
            beginn: beginn(&kennung).unwrap_or_default(),
            vorschau: Some(ordner.join("panorama_thumbnail.jpg"))
                .filter(|p| p.is_file())
                .or(alle.get(alle.len() / 2).map(|k| k.pfad.clone())),
            ordner: ordner.to_path_buf(),
            kennung,
        })
    }
}

/// Alle Panoramen unter einem Ordner, das neueste zuerst
pub fn panoramen(wurzel: &Path) -> Vec<Panorama> {
    let mut alle = Vec::new();
    let mut offen = vec![(wurzel.to_path_buf(), 0)];
    while let Some((ordner, tiefe)) = offen.pop() {
        if let Some(p) = Panorama::lesen(&ordner) {
            alle.push(p);
        } else if tiefe < 3 && !ordner.ends_with("wiki") && !ordner.ends_with("Astronomy") {
            offen.extend(unterordner(&ordner).into_iter().map(|u| (u, tiefe + 1)));
        }
    }
    alle.sort_by(|a, b| b.beginn.cmp(&a.beginn).then_with(|| a.kennung.cmp(&b.kennung)));
    alle
}

/// Setzt das Panorama zusammen. Mit `kante` wird es so verkleinert, dass die lange Seite etwa so viele Pixel misst.
pub fn zusammensetzen(ordner: &Path, kante: Option<usize>, steuerung: &Steuerung) -> Ergebnis<FloatBild> {
    let raster = kacheln(ordner);
    let laden = |k: &Kachel| image::open(&k.pfad).map(|b| b.into_rgb8()).map_err(|e| Fehler::lesen(&k.pfad, e));
    steuerung.weiter("Kacheln laden", 0.0)?;
    let voll: Vec<RgbImage> = raster.par_iter().map(laden).collect::<Ergebnis<_>>()?;
    let masse = voll.first().ok_or_else(|| Fehler::inhalt("In diesem Ordner liegen keine Kacheln"))?.dimensions();
    if voll.iter().any(|b| b.dimensions() != masse) {
        return Err(Fehler::inhalt("Die Kacheln sind verschieden groß"));
    }
    steuerung.weiter("Nähte vermessen", 0.4)?;
    let lagen = lagen(&raster, &voll);
    let (b, h) = (masse.0 as f64, masse.1 as f64);
    let lang = lagen.iter().map(|l| (l.0 + b).max(l.1 + h)).fold(0.0, f64::max);
    let teiler = kante.map_or(1, |k| (lang / k.max(1) as f64).ceil().max(1.0) as u32);
    steuerung.weiter("Zusammensetzen", 0.7)?;
    let klein: Vec<RgbImage> = if teiler == 1 {
        voll
    } else {
        voll.into_par_iter().map(|b| image::imageops::thumbnail(&b, masse.0 / teiler, masse.1 / teiler)).collect()
    };
    let lagen = lagen.iter().map(|l| ((l.0 / teiler as f64).round() as usize, (l.1 / teiler as f64).round() as usize));
    let bild = mischen(&klein, &lagen.collect::<Vec<_>>());
    steuerung.pruefen()?;
    Ok(bild)
}

/// Linke obere Ecke jeder Kachel in Pixeln, die kleinste bei 0
fn lagen(raster: &[Kachel], bilder: &[RgbImage]) -> Vec<(f64, f64)> {
    let (b, h) = (bilder[0].width() as f64, bilder[0].height() as f64);
    let grau: Vec<Grau> = bilder.par_iter().map(Grau::von).collect();
    let an = |z: usize, s: usize| raster.iter().position(|k| (k.zeile, k.spalte) == (z, s));
    let nachbarn: Vec<(usize, usize, bool)> = raster
        .iter()
        .enumerate()
        .flat_map(|(i, k)| {
            let rechts = an(k.zeile, k.spalte + 1).map(|j| (i, j, true));
            rechts.into_iter().chain(an(k.zeile + 1, k.spalte).map(|j| (i, j, false)))
        })
        .collect();
    // (von, nach, dx, dy, Gewicht)
    let kanten: Vec<(usize, usize, f64, f64, f64)> = nachbarn
        .par_iter()
        .map(|&(i, j, quer)| {
            let ueblich = if quer { (b * SCHRITT, 0.0) } else { (0.0, h * SCHRITT) };
            match versatz(&grau[i], &grau[j], ueblich, b * SPIEL) {
                Some((dx, dy)) => (i, j, dx, dy, 1.0),
                None => (i, j, ueblich.0, ueblich.1, 0.02),
            }
        })
        .collect();
    let mut lage: Vec<(f64, f64)> =
        raster.iter().map(|k| (k.spalte as f64 * b * SCHRITT, k.zeile as f64 * h * SCHRITT)).collect();
    // Jede Kachel rückt immer wieder dorthin, wo ihre Nachbarn sie haben wollen, bis alles zusammenpasst
    for _ in 0..400 {
        for i in 1..lage.len() {
            let (mut x, mut y, mut summe) = (0.0, 0.0, 0.0);
            for &(von, nach, dx, dy, g) in kanten.iter().filter(|k| k.0 == i || k.1 == i) {
                let (anker, s) = if nach == i { (lage[von], 1.0) } else { (lage[nach], -1.0) };
                x += g * (anker.0 + s * dx);
                y += g * (anker.1 + s * dy);
                summe += g;
            }
            if summe > 0.0 {
                lage[i] = (x / summe, y / summe);
            }
        }
    }
    let (x0, y0) = lage.iter().fold((f64::MAX, f64::MAX), |(x, y), l| (x.min(l.0), y.min(l.1)));
    lage.iter().map(|l| (l.0 - x0, l.1 - y0)).collect()
}

/// Ein Viertel der Auflösung in Graustufen, zum Vergleichen
struct Grau {
    b: i64,
    h: i64,
    werte: Vec<f32>,
}

const VIERTEL: i64 = 4;

impl Grau {
    fn von(bild: &RgbImage) -> Self {
        let klein = image::imageops::thumbnail(bild, bild.width() / VIERTEL as u32, bild.height() / VIERTEL as u32);
        let werte = klein.pixels().map(|p| p.0.iter().map(|&w| w as f32).sum::<f32>()).collect();
        Self { b: klein.width() as i64, h: klein.height() as i64, werte }
    }
}

/// Um wie viel `b` gegen `a` versetzt ist, in ganzen Pixeln. `None`, wenn sich die Überlappung nicht wiedererkennen
/// lässt.
fn versatz(a: &Grau, b: &Grau, ueblich: (f64, f64), spiel: f64) -> Option<(f64, f64)> {
    let v = VIERTEL as f64;
    let (mut x, mut y) = ((ueblich.0 / v).round() as i64, (ueblich.1 / v).round() as i64);
    let mut bestes = f64::MIN;
    let mut weite = (spiel / v).ceil() as i64;
    // Erst grob im ganzen Spielraum, dann um den besten Fund herum genau
    for schritt in [4i64, 1] {
        let mitte = (x, y);
        for dy in (-weite..=weite).step_by(schritt as usize) {
            for dx in (-weite..=weite).step_by(schritt as usize) {
                let guete = aehnlichkeit(a, b, mitte.0 + dx, mitte.1 + dy, schritt);
                if guete > bestes {
                    (bestes, x, y) = (guete, mitte.0 + dx, mitte.1 + dy);
                }
            }
        }
        weite = schritt;
    }
    (bestes >= AEHNLICH).then_some((x as f64 * v, y as f64 * v))
}

/// Korrelation der gemeinsamen Fläche (-1 bis 1), wenn `b` um (dx, dy) versetzt liegt
fn aehnlichkeit(a: &Grau, b: &Grau, dx: i64, dy: i64, schritt: i64) -> f64 {
    let (mut n, mut sa, mut sb, mut saa, mut sbb, mut sab) = (0f64, 0f64, 0f64, 0f64, 0f64, 0f64);
    for y in (dy.max(0)..a.h.min(b.h + dy)).step_by(schritt as usize) {
        for x in (dx.max(0)..a.b.min(b.b + dx)).step_by(schritt as usize) {
            let p = a.werte[(y * a.b + x) as usize] as f64;
            let q = b.werte[((y - dy) * b.b + x - dx) as usize] as f64;
            n += 1.0;
            sa += p;
            sb += q;
            saa += p * p;
            sbb += q * q;
            sab += p * q;
        }
    }
    let streuung = ((saa - sa * sa / n) * (sbb - sb * sb / n)).sqrt();
    // Einfarbige Flächen passen überall und beweisen nichts
    if n < 100.0 || streuung / n < 4.0 {
        return -1.0;
    }
    (sab - sa * sb / n) / streuung
}

/// Legt die Kacheln übereinander; in den Überlappungen gehen sie weich ineinander über. Werte von 0 bis 1, so wie sie in
/// den Kacheln stehen.
fn mischen(bilder: &[RgbImage], lagen: &[(usize, usize)]) -> FloatBild {
    let (kb, kh) = (bilder[0].width() as usize, bilder[0].height() as usize);
    let b = lagen.iter().map(|l| l.0 + kb).max().unwrap_or(0);
    let h = lagen.iter().map(|l| l.1 + kh).max().unwrap_or(0);
    let zeilen: Vec<Vec<[f32; 3]>> = (0..h)
        .into_par_iter()
        .map(|y| {
            let mut summe = vec![[0f32; 4]; b];
            for (bild, &(lx, ly)) in bilder.iter().zip(lagen).filter(|(_, l)| (l.1..l.1 + kh).contains(&y)) {
                let ky = y - ly;
                let hoch = (ky.min(kh - 1 - ky) + 1) as f32;
                let zeile = &bild.as_raw()[ky * kb * 3..][..kb * 3];
                for (kx, (ziel, farbe)) in summe[lx..].iter_mut().zip(zeile.as_chunks::<3>().0).enumerate() {
                    let gewicht = (kx.min(kb - 1 - kx) + 1) as f32 * hoch;
                    for k in 0..3 {
                        ziel[k] += gewicht * farbe[k] as f32;
                    }
                    ziel[3] += gewicht;
                }
            }
            summe
                .into_iter()
                .map(|s| if s[3] > 0.0 { [0, 1, 2].map(|k| s[k] / s[3] / 255.0) } else { [0.0; 3] })
                .collect()
        })
        .collect();
    let daten = (0..3 * b * h).into_par_iter().map(|i| zeilen[i % (b * h) / b][i % b][i / (b * h)]).collect();
    FloatBild::neu(b, h, 3, daten)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn szene(x: usize, y: usize) -> [u8; 3] {
        let w = |t: f64| (127.0 + 100.0 * t) as u8;
        let (x, y) = (x as f64, y as f64);
        let hell = (x / 37.0).sin() * (y / 23.0).cos() + 0.3 * (x / 11.0 + y / 17.0).sin();
        [w(hell / 1.3), w(hell / 1.5), w(hell / 1.8)]
    }

    /// Schneidet Kacheln mit leicht unregelmäßigem Abstand aus einer Szene und setzt sie wieder zusammen.
    #[test]
    fn aus_kacheln_wird_wieder_die_szene() {
        let wo = tempfile::tempdir().unwrap();
        let (kb, kh) = (800usize, 480usize);
        let xs = [0, 640, 1288];
        let ys = [0, 388];
        for (z, y0) in ys.iter().enumerate() {
            for (s, x0) in xs.iter().enumerate() {
                let bild =
                    RgbImage::from_fn(kb as u32, kh as u32, |x, y| image::Rgb(szene(x0 + x as usize, y0 + y as usize)));
                bild.save(wo.path().join(format!("{z:02}_{s:02}.jpg"))).unwrap();
            }
        }
        let p = Panorama::lesen(wo.path()).unwrap();
        assert_eq!((p.zeilen, p.spalten, p.kacheln), (2, 3, 6));
        let bild = zusammensetzen(wo.path(), None, &Steuerung::still()).unwrap();
        assert_eq!((bild.breite, bild.hoehe), (xs[2] + kb, ys[1] + kh), "der Abstand ist gemessen, nicht angenommen");
        let schlimmster = (0..bild.flaeche())
            .step_by(97)
            .map(|i| (bild.daten[i] * 255.0 - szene(i % bild.breite, i / bild.breite)[0] as f32).abs())
            .fold(0.0, f32::max);
        assert!(schlimmster < 12.0, "größte Abweichung {schlimmster}");
    }

    #[test]
    fn dunkle_kacheln_liegen_im_ueblichen_abstand() {
        let wo = tempfile::tempdir().unwrap();
        for s in 0..2 {
            RgbImage::from_pixel(400, 200, image::Rgb([5, 5, 5]))
                .save(wo.path().join(format!("00_{s:02}.jpg")))
                .unwrap();
        }
        let bild = zusammensetzen(wo.path(), None, &Steuerung::still()).unwrap();
        assert_eq!(bild.breite, 400 + (400.0 * SCHRITT).round() as usize);
        assert!(zusammensetzen(wo.path(), Some(300), &Steuerung::still()).unwrap().breite <= 300);
    }
}
