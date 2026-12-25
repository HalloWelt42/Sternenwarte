//! Was ein Instrument zeigt: Sichtfeld, Auflösung und die Ziele, die dazu passen.

use super::katalog::Objekt;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Instrument {
    pub name: String,
    /// Brennweite und Öffnung in Millimetern
    pub brennweite: f64,
    pub oeffnung: f64,
    /// Pixel des Sensors
    pub breite: u32,
    pub hoehe: u32,
    /// Kantenlänge eines Pixels in Mikrometern
    pub pixel: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Sichtfeld {
    /// Grad
    pub breite: f64,
    pub hoehe: f64,
    /// Bogensekunden je Pixel
    pub massstab: f64,
    pub blende: f64,
}

impl Instrument {
    pub fn vorgaben() -> Vec<Self> {
        vec![
            Self {
                name: "DWARF 3 Tele".into(),
                brennweite: 150.0,
                oeffnung: 35.0,
                breite: 3840,
                hoehe: 2160,
                pixel: 2.0,
            },
            Self {
                name: "DWARF 3 Weitwinkel".into(),
                brennweite: 6.7,
                oeffnung: 2.8,
                breite: 1920,
                hoehe: 1080,
                pixel: 2.9,
            },
        ]
    }

    pub fn sichtfeld(&self) -> Sichtfeld {
        let brennweite = self.brennweite.max(0.1);
        let winkel = |pixel: u32| 2.0 * (pixel as f64 * self.pixel / 1000.0 / (2.0 * brennweite)).atan().to_degrees();
        Sichtfeld {
            breite: winkel(self.breite),
            hoehe: winkel(self.hoehe),
            massstab: 206.265 * self.pixel / brennweite,
            blende: brennweite / self.oeffnung.max(0.1),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Objektfilter {
    pub alles: bool,
    pub grenzhelligkeit: f64,
    /// Ausdehnung in Bogenminuten
    pub kleinste: f64,
    pub groesste: f64,
    pub sterne: bool,
    /// Ausgeblendete Arten
    pub ohne: Vec<String>,
}

impl Objektfilter {
    /// Was ins Bild passt und darin mehr ist als ein Punkt
    pub fn passend(instrument: &Instrument) -> Self {
        let feld = instrument.sichtfeld();
        let rund = |w: f64| (w * 10.0).round() / 10.0;
        Self {
            alles: false,
            grenzhelligkeit: 12.0,
            kleinste: rund((12.0 * feld.massstab / 60.0).max(0.3)),
            groesste: (feld.breite.max(feld.hoehe) * 60.0 * 1.3).round(),
            sterne: true,
            ohne: Vec::new(),
        }
    }

    /// Weshalb ein Objekt nicht gezeigt wird; `None`, wenn es passt
    pub fn ablehnung(&self, o: &Objekt) -> Option<String> {
        let zahl = |w: f64| format!("{w:.1}").replace('.', ",");
        if self.alles {
            return None;
        }
        if self.ohne.contains(&o.art) {
            return Some("Art ausgeblendet".into());
        }
        if let Some(m) = o.mag.filter(|m| *m > self.grenzhelligkeit) {
            return Some(format!("Zu schwach, {} mag", zahl(m)));
        }
        match o.groesse.filter(|g| *g > 0.0) {
            None => (!self.sterne).then(|| "Sterne ausgeblendet".into()),
            Some(g) if g < self.kleinste => Some(format!("Zu klein, {}'", zahl(g))),
            Some(g) if g > self.groesste => Some(format!("Zu groß, {}'", zahl(g))),
            _ => None,
        }
    }
}

#[cfg(test)]
mod pruefung {
    use super::super::katalog::Katalog;
    use super::*;

    #[test]
    fn sichtfeld_des_teles() {
        let s = Instrument::vorgaben()[0].sichtfeld();
        assert!((s.breite - 2.933).abs() < 0.01 && (s.hoehe - 1.65).abs() < 0.01, "{s:?}");
        assert!((s.massstab - 2.75).abs() < 0.01 && (s.blende - 4.29).abs() < 0.01);
    }

    #[test]
    fn filter_nennt_den_grund() {
        let k = Katalog::eingebaut();
        let mut f = Objektfilter::passend(&Instrument::vorgaben()[0]);
        let grund = |f: &Objektfilter, b: &str| f.ablehnung(k.aufloesen(b).unwrap());
        assert_eq!(grund(&f, "M 31"), None);
        assert_eq!(grund(&f, "Arktur"), None);
        f.sterne = false;
        assert_eq!(grund(&f, "Arktur").unwrap(), "Sterne ausgeblendet");
        f.groesste = 60.0;
        assert_eq!(grund(&f, "M 31").unwrap(), "Zu groß, 178,0'");
        f.ohne = vec!["Galaxie".into()];
        assert_eq!(grund(&f, "M 31").unwrap(), "Art ausgeblendet");
        f.alles = true;
        assert_eq!(grund(&f, "M 31"), None);
    }
}
