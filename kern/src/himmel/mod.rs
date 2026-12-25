//! Himmel: Wo steht was, wann ist es zu sehen, und passt es ins Bild?

pub mod gestirne;
pub mod katalog;
pub mod nacht;
pub mod optik;
pub mod vorschlag;

use gestirne::{blick, mond, mondphase, sonne, sternzeit, Blick, Mondphase, Stelle};
use katalog::Objekt;
use optik::Objektfilter;
use serde::{Deserialize, Serialize};

/// Standort in Grad, Norden und Osten positiv
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Ort {
    pub breite: f64,
    pub laenge: f64,
}

/// Der Himmel zu einer Zeit
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Himmelslage {
    pub sternzeit: f64,
    pub sonne: Stelle,
    pub sonnenblick: Blick,
    pub mond: Stelle,
    pub mondblick: Blick,
    pub phase: Mondphase,
}

pub fn himmelslage(zeit: f64, ort: Ort) -> Himmelslage {
    let (sonne, mond) = (sonne(zeit), mond(zeit, ort));
    Himmelslage {
        sternzeit: sternzeit(zeit, ort),
        sonnenblick: blick(sonne, zeit, ort),
        sonne,
        mondblick: blick(mond, zeit, ort),
        mond,
        phase: mondphase(zeit),
    }
}

/// Ob sich das Hinausgehen für ein Objekt gerade lohnt
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub enum Aussicht {
    Gut,
    Leichtbewoelkt,
    Bewoelkt,
    /// Tag oder helle Dämmerung
    Hell,
    /// Unter dem Horizont oder im Dunst darüber
    Unten,
}

/// Tiefer verschwindet alles hinter Dächern, Bäumen und Dunst
const MINDESTHOEHE: f64 = 5.0;
/// Ab der bürgerlichen Dämmerung werden die ersten Ziele sichtbar
const SONNE_TIEF: f64 = -6.0;

pub fn aussicht(hoehe: f64, sonnenhoehe: f64, wolken: Option<f64>) -> Aussicht {
    match wolken {
        _ if hoehe <= MINDESTHOEHE => Aussicht::Unten,
        _ if sonnenhoehe > SONNE_TIEF => Aussicht::Hell,
        Some(w) if w > 70.0 => Aussicht::Bewoelkt,
        Some(w) if w > 30.0 => Aussicht::Leichtbewoelkt,
        _ => Aussicht::Gut,
    }
}

/// Zeile der Objektliste
#[derive(Clone, Debug, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Zeile {
    pub objekt: Objekt,
    pub blick: Blick,
    pub aussicht: Aussicht,
    /// Weshalb der Filter es ausblendet
    pub grund: Option<String>,
}

pub fn zeilen(objekte: &[Objekt], filter: &Objektfilter, zeit: f64, ort: Ort, wolken: Option<f64>) -> Vec<Zeile> {
    let sonnenhoehe = blick(sonne(zeit), zeit, ort).hoehe;
    objekte
        .iter()
        .map(|o| {
            let blick = blick(o.stelle(), zeit, ort);
            let aussicht = aussicht(blick.hoehe, sonnenhoehe, wolken);
            Zeile { blick, aussicht, grund: filter.ablehnung(o), objekt: o.clone() }
        })
        .collect()
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn aussicht_nach_hoehe_licht_und_wolken() {
        assert_eq!(aussicht(4.0, -20.0, Some(0.0)), Aussicht::Unten);
        assert_eq!(aussicht(40.0, -3.0, Some(0.0)), Aussicht::Hell);
        assert_eq!(aussicht(40.0, -20.0, Some(80.0)), Aussicht::Bewoelkt);
        assert_eq!(aussicht(40.0, -20.0, Some(50.0)), Aussicht::Leichtbewoelkt);
        assert_eq!(aussicht(40.0, -20.0, None), Aussicht::Gut);
    }
}
