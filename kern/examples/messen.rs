//! Misst Stapel, Entwicklung und Panoramen an echten Aufnahmen und vergleicht mit früheren Ergebnissen.
//! Aufruf: messen <Ordner mit Aufnahmen> <Ordner für Ergebnisse> [Ordner mit .f32-Vergleichen]

use std::path::Path;
use std::time::Instant;
use sternenwarte_kern::ausgabe::{jpeg, Ausrichtung};
use sternenwarte_kern::entwickeln::{stile, Entwicklung, Grundwerte, Tafel};
use sternenwarte_kern::stapeln::{rauschen, stapeln, Stapelwahl, Verfahren};
use sternenwarte_kern::{lesen, ordner, panorama, FloatBild, Steuerung};

fn vergleich(pfad: &Path) -> Option<FloatBild> {
    let roh = std::fs::read(pfad).ok()?;
    let zahl = |i: usize| i32::from_le_bytes(roh[i * 4..i * 4 + 4].try_into().unwrap()) as usize;
    let (b, h, k) = (zahl(0), zahl(1), zahl(2));
    let alt: Vec<f32> = roh[12..].as_chunks::<4>().0.iter().map(|c| f32::from_le_bytes(*c)).collect();
    // Die frühere Fassung hatte die Zeilen von unten nach oben
    let daten =
        (0..k).flat_map(|k| (0..h).rev().flat_map(move |y| (0..b).map(move |x| (k * h + y) * b + x))).map(|i| alt[i]);
    Some(FloatBild::neu(b, h, k, daten.collect()))
}

fn sichern(bild: &FloatBild, e: &Entwicklung, pfad: &Path) {
    let klein = bild.verkleinert(1600);
    let tafel = Tafel::neu(&Grundwerte::von(&klein), e);
    std::fs::write(pfad, jpeg(&klein, &tafel, Ausrichtung::default(), 90).unwrap()).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (wurzel, ziel) = (Path::new(&a[0]), Path::new(&a[1]));
    std::fs::create_dir_all(ziel).unwrap();
    let alle = ordner::aufnahmen(wurzel);
    for x in &alle {
        let beginn = Instant::now();
        let stapel = x.stapel.as_ref().map(|p| lesen::bild(p));
        let was = match &stapel {
            Some(Ok(b)) => format!("{}x{}x{} Rauschen {:.3}", b.breite, b.hoehe, b.kanaele, rauschen(b)),
            Some(Err(e)) => format!("FEHLER {e}"),
            None => "kein Stapel".into(),
        };
        println!(
            "{:<16} {:<8} {:>4} Bilder {:>6} s Gain {:<4} {:<8} {} | {was} in {:.2} s",
            x.beginn,
            x.ziel,
            x.bilder,
            x.belichtung,
            x.gain,
            x.filter,
            x.kamera,
            beginn.elapsed().as_secs_f32()
        );
        if let Some(Ok(b)) = stapel {
            sichern(
                &b,
                &Entwicklung::default(),
                &ziel.join(format!("geraet_{}.jpg", x.beginn.replace([' ', ':'], "-"))),
            );
        }
    }
    let laeufe = [
        ("M 31", Verfahren::Sigma, 12, 1.0, "M 31_sigma.f32"),
        ("C 20", Verfahren::Mittelwert, 7, 1.0, "C 20_mean.f32"),
        ("2026-05-28 20:45", Verfahren::Schaerfste, 60, 0.3, "2026-05-28-20-45_lucky.f32"),
    ];
    for (wer, verfahren, n, anteil, alt) in laeufe {
        let Some(x) = alle.iter().find(|x| x.ziel == wer || x.beginn == wer) else { continue };
        let wahl = Stapelwahl { verfahren, dunkelbild: true, flat: true, kappa: 2.5, anteil, hoechstens: Some(n) };
        let s = match stapeln(x, &wahl, &Steuerung::still()) {
            Ok(s) => s,
            Err(e) => {
                println!("{wer}: FEHLER {e}");
                continue;
            }
        };
        let b = &s.beleg;
        println!(
            "\n{wer}: {} von {}, Rauschen {:.3} -> {:.3}, {:.2} s\n  dunkel {:?}\n  flat {:?}\n  ausgelassen {:?}",
            b.verwendet, b.von, b.rauschen_einzeln, b.rauschen_stapel, b.sekunden, b.dunkelbild, b.flat, b.ausgelassen
        );
        let e = if verfahren == Verfahren::Schaerfste { stile()[4].werte.clone() } else { Entwicklung::default() };
        sichern(&s.bild, &e, &ziel.join(format!("stapel_{}.jpg", wer.replace([' ', ':'], "-"))));
        if let Some(v) = a.get(2).and_then(|o| vergleich(&Path::new(o).join(alt))) {
            println!("  früher: Rauschen {:.3}, Spanne {:?} gegen {:?}", rauschen(&v), v.spanne(), s.bild.spanne());
            sichern(&v, &e, &ziel.join(format!("frueher_{}.jpg", wer.replace([' ', ':'], "-"))));
        }
    }
    for p in panorama::panoramen(wurzel) {
        let beginn = Instant::now();
        match panorama::zusammensetzen(&p.ordner, Some(3000), &Steuerung::still()) {
            Ok(bild) => {
                println!(
                    "Panorama {}x{} -> {}x{} in {:.2} s",
                    p.zeilen,
                    p.spalten,
                    bild.breite,
                    bild.hoehe,
                    beginn.elapsed().as_secs_f32()
                );
                let tafel = Tafel::neu(&Grundwerte::von(&bild), &stile()[0].werte);
                std::fs::write(
                    ziel.join(format!("panorama_{}x{}.jpg", p.zeilen, p.spalten)),
                    jpeg(&bild, &tafel, Ausrichtung::default(), 90).unwrap(),
                )
                .unwrap();
            }
            Err(e) => println!("Panorama {}: FEHLER {e}", p.kennung),
        }
    }
}
