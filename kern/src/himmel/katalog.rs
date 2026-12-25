//! Was am Himmel steht: der kleine Katalog lohnender Ziele und der große der Sterne.

use super::gestirne::Stelle;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct Objekt {
    pub id: String,
    /// Der geläufigste Name, etwa "Andromedagalaxie"
    #[serde(default)]
    pub name: String,
    /// Kürzeste Katalogbezeichnung, etwa "M 31"
    #[serde(default)]
    pub bezeichnung: String,
    pub namen: Vec<String>,
    pub art: String,
    pub sternbild: String,
    pub ra: f64,
    pub dec: f64,
    #[serde(default)]
    pub mag: Option<f64>,
    /// Größte Ausdehnung in Bogenminuten; fehlt bei Sternen
    #[serde(default)]
    pub groesse: Option<f64>,
    /// Titel des Artikels
    #[serde(default)]
    pub artikel: Option<String>,
}

impl Objekt {
    pub fn stelle(&self) -> Stelle {
        Stelle { ra: self.ra, dec: self.dec }
    }

    fn benannt(mut self) -> Self {
        self.bezeichnung = self.namen.first().cloned().unwrap_or_else(|| self.id.clone());
        let artikel = self.artikel.as_deref().map(|a| a.split(" (").next().unwrap_or(a).to_string());
        self.name = artikel.unwrap_or_else(|| self.bezeichnung.clone());
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
pub struct Sternbild {
    pub name: String,
    /// Stelle für die Beschriftung
    pub ra: f64,
    pub dec: f64,
    /// Linienzüge aus Punkten [ra, dec]
    pub linien: Vec<Vec<[f64; 2]>>,
}

pub fn sternbilder() -> &'static [Sternbild] {
    static ALLE: OnceLock<Vec<Sternbild>> = OnceLock::new();
    ALLE.get_or_init(|| {
        serde_json::from_str(include_str!("../../daten/sternbilder.json")).expect("sternbilder.json ist lesbar")
    })
}

/// Ohne Akzente und in Kleinbuchstaben, damit "Kapella" auch "kapélla" findet
fn gefaltet(text: &str) -> String {
    text.trim().nfd().filter(|z| !unicode_normalization::char::is_combining_mark(*z)).collect::<String>().to_lowercase()
}

/// Nur Buchstaben und Ziffern: "M 31" und "m31" sind dasselbe
fn kennung(text: &str) -> String {
    gefaltet(text).chars().filter(|z| z.is_alphanumeric()).collect()
}

pub struct Katalog {
    pub objekte: Vec<Objekt>,
    nach_kennung: HashMap<String, usize>,
}

impl Katalog {
    pub fn eingebaut() -> &'static Self {
        static EINER: OnceLock<Katalog> = OnceLock::new();
        EINER.get_or_init(|| {
            let roh: Vec<Objekt> =
                serde_json::from_str(include_str!("../../daten/katalog.json")).expect("katalog.json ist lesbar");
            let mut objekte: Vec<Objekt> = roh.into_iter().map(Objekt::benannt).collect();
            objekte.sort_by(|a, b| a.mag.unwrap_or(99.0).total_cmp(&b.mag.unwrap_or(99.0)));
            let mut nach_kennung = HashMap::new();
            for (i, o) in objekte.iter().enumerate() {
                for n in o.namen.iter().chain([&o.id, &o.name]) {
                    nach_kennung.entry(kennung(n)).or_insert(i);
                }
            }
            Katalog { objekte, nach_kennung }
        })
    }

    pub fn aufloesen(&self, bezeichnung: &str) -> Option<&Objekt> {
        self.nach_kennung.get(&kennung(bezeichnung)).map(|&i| &self.objekte[i])
    }

    /// Beste Treffer zuerst
    pub fn suchen(&self, text: &str) -> Vec<&Objekt> {
        let (frage, k) = (gefaltet(text), kennung(text));
        if k.is_empty() {
            return Vec::new();
        }
        let wert = |o: &Objekt| {
            let namen = o.namen.iter().chain([&o.name]).map(|n| {
                let n = gefaltet(n);
                match n {
                    _ if n == frage || kennung(&n) == k => 100,
                    _ if n.starts_with(&frage) => 70,
                    _ if kennung(&n).starts_with(&k) => 55,
                    _ if n.contains(&frage) => 40,
                    _ => 0,
                }
            });
            let sonst = [&o.art, &o.sternbild].iter().any(|t| gefaltet(t).starts_with(&frage));
            namen.max().unwrap_or(0).max(if sonst { 20 } else { 0 })
        };
        let mut treffer: Vec<(i32, &Objekt)> =
            self.objekte.iter().map(|o| (wert(o), o)).filter(|(w, _)| *w > 0).collect();
        treffer.sort_by_key(|(w, _)| -w);
        treffer.into_iter().map(|(_, o)| o).collect()
    }
}

#[derive(Clone, Debug)]
pub struct Stern {
    pub ra: f32,
    pub dec: f32,
    pub mag: f32,
    /// Farbe: unter 0 bläulich, über 1 rötlich
    pub farbe: f32,
    hip: i32,
    hd: i32,
    sternbild: [u8; 3],
    pub eigenname: bool,
    pub name: String,
}

/// Rund 90.000 Sterne, der hellste zuerst
pub struct Sternkatalog {
    pub sterne: Vec<Stern>,
}

impl Sternkatalog {
    pub fn eingebaut() -> &'static Self {
        static EINER: OnceLock<Sternkatalog> = OnceLock::new();
        EINER.get_or_init(|| Self::lesen(include_bytes!("../../daten/sterne.bin")).expect("sterne.bin ist lesbar"))
    }

    fn lesen(roh: &[u8]) -> Option<Self> {
        let mut rest = roh;
        let mut nehmen = |n: usize| -> Option<&[u8]> {
            let (vorn, hinten) = rest.split_at_checked(n)?;
            rest = hinten;
            Some(vorn)
        };
        let anzahl = i32::from_le_bytes(nehmen(4)?.try_into().ok()?);
        let sterne = (0..anzahl)
            .map(|_| {
                let kopf = nehmen(29)?;
                let vier = |i: usize| -> [u8; 4] { [kopf[i], kopf[i + 1], kopf[i + 2], kopf[i + 3]] };
                Some(Stern {
                    ra: f32::from_le_bytes(vier(0)),
                    dec: f32::from_le_bytes(vier(4)),
                    mag: f32::from_le_bytes(vier(8)),
                    farbe: f32::from_le_bytes(vier(12)),
                    hip: i32::from_le_bytes(vier(16)),
                    hd: i32::from_le_bytes(vier(20)),
                    sternbild: [kopf[24], kopf[25], kopf[26]],
                    eigenname: kopf[27] & 1 == 1,
                    name: String::from_utf8_lossy(nehmen(kopf[28] as usize)?).into_owned(),
                })
            })
            .collect::<Option<_>>()?;
        Some(Self { sterne })
    }

    /// Für die Karte: je Stern ra, dec, Helligkeit und Farbe als f32, bis zur angegebenen Helligkeit
    pub fn als_bytes(&self, bis: f32) -> Vec<u8> {
        self.sterne
            .iter()
            .take_while(|s| s.mag <= bis)
            .flat_map(|s| [s.ra, s.dec, s.mag, s.farbe])
            .flat_map(f32::to_le_bytes)
            .collect()
    }

    pub fn objekt(&self, nummer: usize) -> Option<Objekt> {
        let s = self.sterne.get(nummer)?;
        let mut namen: Vec<String> = Vec::new();
        namen.extend(Some(s.name.clone()).filter(|n| !n.is_empty()));
        namen.extend((s.hd > 0).then(|| format!("HD {}", s.hd)));
        namen.extend((s.hip > 0).then(|| format!("HIP {}", s.hip)));
        // Kennt ihn der kleine Katalog, dann mit dessen Namen und Artikel
        if let Some(o) = namen.iter().find_map(|n| Katalog::eingebaut().aufloesen(n)) {
            return Some(o.clone());
        }
        let runden = |w: f32| (w as f64 * 1e4).round() / 1e4;
        Some(
            Objekt {
                id: format!("stern-{nummer}"),
                name: String::new(),
                bezeichnung: String::new(),
                artikel: s.eigenname.then(|| s.name.clone()),
                namen: if namen.is_empty() { vec!["Stern ohne Namen".into()] } else { namen },
                art: "Stern".into(),
                sternbild: sternbildname(&String::from_utf8_lossy(&s.sternbild)).into(),
                ra: runden(s.ra),
                dec: runden(s.dec),
                mag: Some((s.mag as f64 * 100.0).round() / 100.0),
                groesse: None,
            }
            .benannt(),
        )
    }

    /// Nummer und Name der hellsten Sterne für die Beschriftung der Karte, geschrieben wie im Verzeichnis der Ziele
    pub fn helle_namen(&self, bis: f32) -> Vec<(u32, String)> {
        let helle = self.sterne.iter().enumerate().take_while(|(_, s)| s.mag <= bis);
        helle.filter(|(_, s)| s.eigenname).filter_map(|(i, _)| Some((i as u32, self.objekt(i)?.name))).collect()
    }

    /// Sucht nach Namen oder nach HD- und HIP-Nummer.
    pub fn suchen(&self, text: &str, hoechstens: usize) -> Vec<Objekt> {
        let (frage, k) = (gefaltet(text), kennung(text));
        let nummer = |vor: &str| k.strip_prefix(vor).and_then(|z| z.parse::<i32>().ok()).filter(|z| *z > 0);
        let (hip, hd) = (nummer("hip"), nummer("hd"));
        let wert = |s: &Stern| {
            if hip.is_some() || hd.is_some() {
                return if hip == Some(s.hip) || (hip.is_none() && hd == Some(s.hd)) { 100 } else { 0 };
            }
            if s.name.is_empty() {
                return 0;
            }
            match gefaltet(&s.name) {
                n if n == frage => 100,
                n if n.starts_with(&frage) => 70,
                n if n.contains(&frage) => 40,
                _ => 0,
            }
        };
        let mut treffer: Vec<(i32, usize)> =
            self.sterne.iter().enumerate().map(|(i, s)| (wert(s), i)).filter(|(w, _)| *w > 0).collect();
        treffer.sort_by_key(|(w, i)| (-w, *i));
        treffer.into_iter().take(hoechstens).filter_map(|(_, i)| self.objekt(i)).collect()
    }
}

/// Ziele und Sterne zu einem Suchtext, jedes nur einmal
pub fn suchen(text: &str, hoechstens: usize) -> Vec<Objekt> {
    let mut alle: Vec<Objekt> = Katalog::eingebaut().suchen(text).into_iter().cloned().collect();
    if text.trim().chars().count() >= 3 {
        for o in Sternkatalog::eingebaut().suchen(text, hoechstens) {
            if !alle.iter().any(|a| a.id == o.id) {
                alle.push(o);
            }
        }
    }
    alle.truncate(hoechstens);
    alle
}

fn sternbildname(kuerzel: &str) -> &str {
    const NAMEN: &str = include_str!("../../daten/sternbildnamen.txt");
    let kuerzel = kuerzel.trim();
    NAMEN.lines().filter_map(|z| z.split_once('=')).find(|(k, _)| *k == kuerzel).map_or(kuerzel, |(_, n)| n)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn loest_bezeichnungen_des_teleskops_auf() {
        let name = |b: &str| Katalog::eingebaut().aufloesen(b).map(|o| (o.name.as_str(), o.bezeichnung.as_str()));
        assert_eq!(name("M 31"), Some(("Andromedagalaxie", "M 31")));
        assert_eq!(name("m31"), Some(("Andromedagalaxie", "M 31")));
        assert_eq!(name("HD 124897").unwrap().0, "Arktur");
        assert_eq!(name("C 20").unwrap().0, "Nordamerikanebel");
        assert_eq!(name("Quatsch"), None);
    }

    #[test]
    fn suche_findet_ziele_und_sterne() {
        let namen = |t: &str| suchen(t, 40).into_iter().map(|o| o.name).collect::<Vec<_>>();
        assert_eq!(namen("andromeda")[0], "Andromedagalaxie");
        assert_eq!(namen("m31")[0], "Andromedagalaxie");
        assert_eq!(namen("sirius").iter().filter(|n| *n == "Sirius").count(), 1, "nicht doppelt");
        assert_eq!(namen("HIP 32349")[0], "Sirius");
        assert!(namen("galaxie").len() > 20);
        assert!(namen("").is_empty() && namen("  ").is_empty());
        let karte = Sternkatalog::eingebaut().helle_namen(1.5);
        assert!(karte.iter().any(|(_, n)| n == "Arktur") && !karte.iter().any(|(_, n)| n == "Arcturus" || n == "Vega"));
    }

    #[test]
    fn sternkatalog_ist_vollstaendig_und_nach_helligkeit_sortiert() {
        let k = Sternkatalog::eingebaut();
        assert_eq!(k.sterne.len(), 90_810);
        assert!(k.sterne.windows(2).all(|w| w[0].mag <= w[1].mag));
        assert_eq!(k.als_bytes(99.0).len(), 90_810 * 16);
        assert_eq!(k.objekt(0).unwrap().name, "Sirius");
        assert!(k.objekt(90_810).is_none());
    }

    #[test]
    fn alle_objekte_sind_stimmig() {
        for o in &Katalog::eingebaut().objekte {
            assert!((0.0..360.0).contains(&o.ra) && (-90.0..=90.0).contains(&o.dec), "{o:?}");
            assert!(!o.name.is_empty() && !o.bezeichnung.is_empty());
        }
        assert_eq!(sternbilder().len(), 29);
        assert_eq!(sternbildname("UMa"), "Großer Bär");
    }
}
