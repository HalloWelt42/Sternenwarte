//! Verlauf einer Nacht für ein Ziel: Höhenkurve, Dunkelheit, Mond, Auf- und Untergang.

use super::gestirne::{abstand, blick, mond, mondphase, sonne, Stelle};
use super::Ort;
use serde::{Deserialize, Serialize};

pub(super) const MINUTE: f64 = 60_000.0;
pub(super) const TAG: f64 = 1440.0 * MINUTE;
/// Die Lufthülle hebt Gestirne am Horizont scheinbar um gut ein halbes Grad an
const HORIZONT: f64 = -0.5667;
/// Ganz dunkel ist es, wenn die Sonne 18 Grad unter dem Horizont steht. In Mitteleuropa kommt das um die Sommersonnenwende
/// nicht vor; dann zählt die nächsthellere Stufe.
pub(super) const DUNKEL: [f64; 3] = [-18.0, -12.0, -6.0];

#[derive(Clone, Copy, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Zeitraum {
    pub von: f64,
    pub bis: f64,
}

#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Nacht {
    /// Beginn der Kurven, 24 Stunden, ein Wert alle `schritt` Millisekunden
    pub von: f64,
    pub schritt: f64,
    pub ziel: Vec<f32>,
    pub sonne: Vec<f32>,
    pub mond: Vec<f32>,
    pub dunkel: Option<Zeitraum>,
    /// Sonnenhöhe, ab der `dunkel` gilt
    pub dunkelstufe: f64,
    /// Höchster Stand in den 24 Stunden
    pub hoechste: f64,
    pub hoechststand: f64,
    /// Höchster Stand, solange es dunkel ist
    pub beste: Option<f64>,
    pub beste_zeit: Option<f64>,
    /// Nächster Auf- und Untergang ab der gefragten Zeit
    pub aufgang: Option<f64>,
    pub untergang: Option<f64>,
    pub geht_nie_unter: bool,
    pub geht_nie_auf: bool,
    pub mondabstand: f64,
    pub mond_beleuchtet: f64,
}

/// Wofür eine Nacht gerechnet wird. Sonne und Mond wandern dabei weiter.
#[derive(Clone, Copy, Debug, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase", tag = "art")]
pub enum Ziel {
    Fest { ra: f64, dec: f64 },
    Sonne,
    Mond,
}

impl Ziel {
    fn stelle(self, zeit: f64, ort: Ort) -> Stelle {
        match self {
            Self::Fest { ra, dec } => Stelle { ra, dec },
            Self::Sonne => sonne(zeit),
            Self::Mond => mond(zeit, ort),
        }
    }
}

/// `von` ist der Mittag vor der Nacht, `zeit` der Augenblick, für den Auf- und Untergang gesucht werden.
pub fn nacht(ziel: Ziel, ort: Ort, von: f64, zeit: f64) -> Nacht {
    let schritt = 10.0 * MINUTE;
    let zeiten: Vec<f64> = (0..=(TAG / schritt) as usize).map(|i| von + i as f64 * schritt).collect();
    let kurve = |f: &dyn Fn(f64) -> f64| -> Vec<f32> { zeiten.iter().map(|&t| f(t) as f32).collect() };
    let hoehe = |t: f64| blick(ziel.stelle(t, ort), t, ort).hoehe;
    let sonnenhoehe = |t: f64| blick(sonne(t), t, ort).hoehe;

    let (dunkelstufe, dunkel) = DUNKEL
        .iter()
        .find_map(|&stufe| dunkelheit(&sonnenhoehe, stufe, &zeiten).map(|z| (stufe, Some(z))))
        .unwrap_or((DUNKEL[2], None));
    let (hoechststand, hoechste) = gipfel(&hoehe, von, von + TAG);
    let beste = dunkel.map(|d| gipfel(&hoehe, d.von, d.bis));
    let ab_jetzt = |steigt: bool| {
        (0..=288).find_map(|i| {
            let t = zeit + i as f64 * 5.0 * MINUTE;
            durchgang(&hoehe, HORIZONT, t, t + 5.0 * MINUTE).filter(|(_, auf)| *auf == steigt).map(|(t, _)| t)
        })
    };
    let (aufgang, untergang) = (ab_jetzt(true), ab_jetzt(false));
    let mitte = beste.map_or(zeit, |b| b.0);
    Nacht {
        von,
        schritt,
        ziel: kurve(&hoehe),
        sonne: kurve(&sonnenhoehe),
        mond: kurve(&|t| blick(mond(t, ort), t, ort).hoehe),
        dunkel,
        dunkelstufe,
        hoechste,
        hoechststand,
        beste: beste.map(|b| b.1).filter(|h| *h > 0.0),
        beste_zeit: beste.filter(|b| b.1 > 0.0).map(|b| b.0),
        geht_nie_unter: aufgang.is_none() && untergang.is_none() && hoechste > HORIZONT,
        geht_nie_auf: hoechste <= HORIZONT,
        aufgang,
        untergang,
        mondabstand: abstand(ziel.stelle(mitte, ort), mond(mitte, ort)),
        mond_beleuchtet: mondphase(mitte).beleuchtet,
    }
}

/// Zeit, in der eine Höhe durch `stufe` geht, und ob sie dabei steigt
fn durchgang(hoehe: &dyn Fn(f64) -> f64, stufe: f64, mut a: f64, mut b: f64) -> Option<(f64, bool)> {
    let steigt = hoehe(a) <= stufe;
    if steigt == (hoehe(b) <= stufe) {
        return None;
    }
    while b - a > 1000.0 {
        let m = (a + b) / 2.0;
        if (hoehe(m) <= stufe) == steigt {
            a = m;
        } else {
            b = m;
        }
    }
    Some((b, steigt))
}

pub(super) fn dunkelheit(sonne: &dyn Fn(f64) -> f64, stufe: f64, zeiten: &[f64]) -> Option<Zeitraum> {
    let wechsel: Vec<(f64, bool)> = zeiten.windows(2).filter_map(|w| durchgang(sonne, stufe, w[0], w[1])).collect();
    let (erste, letzte) = (*zeiten.first()?, *zeiten.last()?);
    if wechsel.is_empty() {
        return (sonne(erste) <= stufe).then_some(Zeitraum { von: erste, bis: letzte });
    }
    let von = wechsel.iter().find(|w| !w.1).map_or(erste, |w| w.0);
    let bis = wechsel.iter().find(|w| w.1 && w.0 > von).map_or(letzte, |w| w.0);
    Some(Zeitraum { von, bis })
}

/// Zeit und Wert des höchsten Stands, auf die Minute
fn gipfel(hoehe: &dyn Fn(f64) -> f64, von: f64, bis: f64) -> (f64, f64) {
    let bester = |a: f64, b: f64, schritt: f64| {
        (0..=((b - a) / schritt) as usize)
            .map(|i| a + i as f64 * schritt)
            .chain([b])
            .map(|t| (t, hoehe(t)))
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .unwrap_or((a, hoehe(a)))
    };
    let (t, _) = bester(von, bis, 10.0 * MINUTE);
    bester((t - 10.0 * MINUTE).max(von), (t + 10.0 * MINUTE).min(bis), MINUTE)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    const ORT: Ort = Ort { breite: 52.52, laenge: 13.41 };
    const M31: Ziel = Ziel::Fest { ra: 10.6847, dec: 41.2691 };
    /// 25. Dezember 2026, 12 Uhr MEZ
    const MITTAG: f64 = 1_798_196_400_000.0;
    const STUNDE: f64 = 60.0 * MINUTE;

    #[test]
    fn winternacht() {
        let n = nacht(M31, ORT, MITTAG, MITTAG);
        assert_eq!((n.ziel.len(), n.dunkelstufe), (145, -18.0));
        let d = n.dunkel.unwrap();
        // Sonnenuntergang gegen 16:05 Uhr, zwei Stunden später ist es ganz dunkel
        assert!((d.von - MITTAG - 6.15 * STUNDE).abs() < 0.25 * STUNDE, "{}", (d.von - MITTAG) / STUNDE);
        assert!((n.hoechste - (90.0 - 52.52 + 41.2691)).abs() < 0.02, "{}", n.hoechste);
        // Beide Gipfel sind auf die Minute gesucht, da bleibt ein Hauch Unterschied
        assert!(n.beste.unwrap() <= n.hoechste + 0.001 && n.beste_zeit.unwrap() >= d.von, "{n:?}");
    }

    #[test]
    fn sommernacht_wird_nicht_ganz_dunkel() {
        // 21. Juni 2026, 12 Uhr MESZ
        let n = nacht(M31, ORT, 1_782_036_000_000.0, 1_782_036_000_000.0);
        assert_eq!(n.dunkelstufe, -12.0);
    }

    #[test]
    fn der_mond_geht_jeden_tag_spaeter_auf() {
        let auf = |tag: f64| nacht(Ziel::Mond, ORT, MITTAG + tag * TAG, MITTAG + tag * TAG).aufgang.unwrap();
        let spaeter = (auf(1.0) - auf(0.0) - TAG) / MINUTE;
        assert!((15.0..100.0).contains(&spaeter), "{spaeter}");
        assert_eq!(nacht(Ziel::Mond, ORT, MITTAG, MITTAG).mondabstand, 0.0);
    }

    #[test]
    fn auf_und_untergang() {
        let stern = |dec| nacht(Ziel::Fest { ra: 100.0, dec }, ORT, MITTAG, MITTAG);
        let polnah = stern(80.0);
        assert!(polnah.geht_nie_unter && polnah.aufgang.is_none());
        let tief = stern(-60.0);
        assert!(tief.geht_nie_auf && !tief.geht_nie_unter && tief.beste.is_none());
        let n = stern(0.0);
        for t in [n.aufgang.unwrap(), n.untergang.unwrap()] {
            assert!((blick(Stelle { ra: 100.0, dec: 0.0 }, t, ORT).hoehe - HORIZONT).abs() < 0.01);
            assert!((MITTAG..MITTAG + TAG + STUNDE).contains(&t));
        }
    }
}
