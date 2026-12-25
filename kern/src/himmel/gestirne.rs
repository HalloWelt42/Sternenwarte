//! Zeit, Sonne und Mond. Formeln nach Meeus und Schlyter; für die Planung einer Nacht genau genug (Sonne etwa 0,01°,
//! Mond etwa 0,2°). Zeiten sind Millisekunden seit 1970, Winkel stehen in Grad.

use super::Ort;
use serde::Serialize;

/// Stelle am Himmel, auf den Äquator bezogen
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Stelle {
    pub ra: f64,
    pub dec: f64,
}

/// Stelle am Himmel, vom Standort aus gesehen
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Blick {
    pub hoehe: f64,
    /// Von Norden über Osten
    pub azimut: f64,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Mondphase {
    /// Beleuchteter Anteil, 0 bis 1
    pub beleuchtet: f64,
    pub zunehmend: bool,
    pub name: &'static str,
}

/// Tage seit dem 1. Januar 2000, 12 Uhr
fn tage(zeit: f64) -> f64 {
    zeit / 86_400_000.0 + 2_440_587.5 - 2_451_545.0
}

fn rund(grad: f64) -> f64 {
    grad.rem_euclid(360.0)
}

/// Sternzeit am Ort
pub fn sternzeit(zeit: f64, ort: Ort) -> f64 {
    rund(280.460_618_37 + 360.985_647_366_29 * tage(zeit) + ort.laenge)
}

pub fn blick(stelle: Stelle, zeit: f64, ort: Ort) -> Blick {
    let stunde = (sternzeit(zeit, ort) - stelle.ra).to_radians();
    let (dec, breite) = (stelle.dec.to_radians(), ort.breite.to_radians());
    let hoehe = (breite.sin() * dec.sin() + breite.cos() * dec.cos() * stunde.cos()).clamp(-1.0, 1.0).asin();
    let ost = -dec.cos() * stunde.sin();
    let nord = dec.sin() * breite.cos() - dec.cos() * stunde.cos() * breite.sin();
    Blick { hoehe: hoehe.to_degrees(), azimut: rund(ost.atan2(nord).to_degrees()) }
}

/// Winkel zwischen zwei Stellen
pub fn abstand(a: Stelle, b: Stelle) -> f64 {
    let (d1, d2) = (a.dec.to_radians(), b.dec.to_radians());
    let halb = |x: f64| (x / 2.0).sin().powi(2);
    let h = halb(d2 - d1) + d1.cos() * d2.cos() * halb((b.ra - a.ra).to_radians());
    2.0 * h.sqrt().min(1.0).asin().to_degrees()
}

fn sonnenlaenge(zeit: f64) -> f64 {
    let d = tage(zeit);
    let g = (357.528 + 0.985_600_3 * d).to_radians();
    rund(280.460 + 0.985_647_4 * d + 1.915 * g.sin() + 0.020 * (2.0 * g).sin())
}

fn schiefe(zeit: f64) -> f64 {
    (23.439 - 0.000_000_4 * tage(zeit)).to_radians()
}

fn aus_ekliptik(laenge: f64, breite: f64, zeit: f64) -> Stelle {
    let (l, b, e) = (laenge.to_radians(), breite.to_radians(), schiefe(zeit));
    let x = b.cos() * l.cos();
    let y = e.cos() * b.cos() * l.sin() - e.sin() * b.sin();
    let z = e.sin() * b.cos() * l.sin() + e.cos() * b.sin();
    Stelle { ra: rund(y.atan2(x).to_degrees()), dec: z.asin().to_degrees() }
}

pub fn sonne(zeit: f64) -> Stelle {
    aus_ekliptik(sonnenlaenge(zeit), 0.0, zeit)
}

/// Länge und Breite in der Ekliptik, Abstand in Erdradien
fn mond_ekliptik(zeit: f64) -> (f64, f64, f64) {
    let d = tage(zeit) + 1.5;
    let sin = |g: f64| g.to_radians().sin();
    let cos = |g: f64| g.to_radians().cos();
    let sonne_m = 356.0470 + 0.985_600_258_5 * d;
    let sonne_l = 282.9404 + 4.709_35e-5 * d + sonne_m;
    let (knoten, neigung) = (125.1228 - 0.052_953_808_3 * d, 5.1454);
    let (w, a, e) = (318.0634 + 0.164_357_322_3 * d, 60.2666, 0.0549f64);
    let m = rund(115.3654 + 13.064_992_950_9 * d);

    let mut ex = m + e.to_degrees() * sin(m) * (1.0 + e * cos(m));
    for _ in 0..6 {
        ex -= (ex - e.to_degrees() * sin(ex) - m) / (1.0 - e * cos(ex));
    }
    let (xv, yv) = (a * (cos(ex) - e), a * (1.0 - e * e).sqrt() * sin(ex));
    let u = yv.atan2(xv).to_degrees() + w;
    let r = xv.hypot(yv);
    let x = cos(knoten) * cos(u) - sin(knoten) * sin(u) * cos(neigung);
    let y = sin(knoten) * cos(u) + cos(knoten) * sin(u) * cos(neigung);
    let z = sin(u) * sin(neigung);

    // Störungen durch die Sonne
    let l = knoten + w + m;
    let (el, f) = (l - sonne_l, l - knoten);
    let laenge = y.atan2(x).to_degrees() - 1.274 * sin(m - 2.0 * el) + 0.658 * sin(2.0 * el)
        - 0.186 * sin(sonne_m)
        - 0.059 * sin(2.0 * m - 2.0 * el)
        - 0.057 * sin(m - 2.0 * el + sonne_m)
        + 0.053 * sin(m + 2.0 * el)
        + 0.046 * sin(2.0 * el - sonne_m)
        + 0.041 * sin(m - sonne_m)
        - 0.035 * sin(el)
        - 0.031 * sin(m + sonne_m)
        - 0.015 * sin(2.0 * f - 2.0 * el)
        + 0.011 * sin(m - 4.0 * el);
    let breite = z.atan2(x.hypot(y)).to_degrees()
        - 0.173 * sin(f - 2.0 * el)
        - 0.055 * sin(m - f - 2.0 * el)
        - 0.046 * sin(m + f - 2.0 * el)
        + 0.033 * sin(f + 2.0 * el)
        + 0.017 * sin(2.0 * m + f);
    let abstand = r - 0.58 * cos(m - 2.0 * el) - 0.46 * cos(2.0 * el);
    (rund(laenge), breite, abstand)
}

/// Der Mond, wie er am Ort steht. Er ist so nah, dass er vom Rand der Erde aus bis zu ein Grad tiefer erscheint als von
/// ihrer Mitte.
pub fn mond(zeit: f64, ort: Ort) -> Stelle {
    let (laenge, breite, abstand) = mond_ekliptik(zeit);
    let mitte = aus_ekliptik(laenge, breite, zeit);
    let (ra, dec) = (mitte.ra.to_radians(), mitte.dec.to_radians());
    let (stern, b) = (sternzeit(zeit, ort).to_radians(), ort.breite.to_radians());
    let x = abstand * dec.cos() * ra.cos() - b.cos() * stern.cos();
    let y = abstand * dec.cos() * ra.sin() - b.cos() * stern.sin();
    let z = abstand * dec.sin() - b.sin();
    Stelle { ra: rund(y.atan2(x).to_degrees()), dec: z.atan2(x.hypot(y)).to_degrees() }
}

pub fn mondphase(zeit: f64) -> Mondphase {
    let winkel = rund(mond_ekliptik(zeit).0 - sonnenlaenge(zeit));
    let name = match winkel {
        w if !(12.0..348.0).contains(&w) => "Neumond",
        w if w < 80.0 => "Zunehmende Sichel",
        w if w < 100.0 => "Erstes Viertel",
        w if w < 168.0 => "Zunehmender Mond",
        w if w < 192.0 => "Vollmond",
        w if w < 260.0 => "Abnehmender Mond",
        w if w < 280.0 => "Letztes Viertel",
        _ => "Abnehmende Sichel",
    };
    Mondphase { beleuchtet: (1.0 - winkel.to_radians().cos()) / 2.0, zunehmend: winkel < 180.0, name }
}

#[cfg(test)]
mod pruefung {
    use super::*;

    const GREENWICH: Ort = Ort { breite: 51.4779, laenge: 0.0 };

    fn nah(ist: f64, soll: f64, spiel: f64) {
        assert!((ist - soll).abs() <= spiel, "{ist} statt {soll}");
    }

    #[test]
    fn sternzeit_nach_meeus() {
        // 10. April 1987, 19:21 Uhr UT: 8 h 34 min 57,1 s
        nah(sternzeit(545_080_860_000.0, GREENWICH), 128.737_873, 1e-3);
    }

    #[test]
    fn mond_nach_meeus() {
        // 12. April 1992, 0 Uhr: Länge 133,1626°, Breite -3,2291°, Abstand 368409,7 km
        let (l, b, r) = mond_ekliptik(703_036_800_000.0);
        nah(l, 133.1626, 0.2);
        nah(b, -3.2291, 0.2);
        nah(r * 6378.14, 368_409.7, 1500.0);
    }

    #[test]
    fn sonne_zur_tagundnachtgleiche() {
        // 20. März 2024, 03:06 Uhr UT
        nah(sonne(1_710_903_960_000.0).dec, 0.0, 0.02);
    }

    #[test]
    fn phasen_bekannter_tage() {
        // Neumond bei der Sonnenfinsternis am 8. April 2024, Vollmond am 23. April 2024
        let neu = mondphase(1_712_600_400_000.0);
        assert!(neu.name == "Neumond" && neu.beleuchtet < 0.001);
        assert!(mondphase(1_713_916_140_000.0).beleuchtet > 0.998);
        let halb = mondphase(1_713_207_180_000.0);
        assert!(halb.name == "Erstes Viertel" && halb.zunehmend);
    }

    #[test]
    fn der_himmelspol_steht_im_norden_so_hoch_wie_die_breite() {
        let b = blick(Stelle { ra: 0.0, dec: 90.0 }, 1.7e12, GREENWICH);
        nah(b.hoehe, 51.4779, 1e-6);
        let im_sueden = blick(Stelle { ra: sternzeit(1.7e12, GREENWICH), dec: 0.0 }, 1.7e12, GREENWICH);
        nah(im_sueden.azimut, 180.0, 1e-6);
        nah(im_sueden.hoehe, 90.0 - 51.4779, 1e-6);
    }

    #[test]
    fn naehe_senkt_den_mond() {
        let t = 1.7e12;
        let (l, b, _) = mond_ekliptik(t);
        let mitte = blick(aus_ekliptik(l, b, t), t, GREENWICH).hoehe;
        let ort = blick(mond(t, GREENWICH), t, GREENWICH).hoehe;
        nah(mitte - ort, 0.95 * mitte.to_radians().cos(), 0.08);
    }
}
