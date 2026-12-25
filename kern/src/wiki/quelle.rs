//! Abfragen an die Wikipedia. Der Kern baut Adressen und liest Antworten; geladen wird über eine Funktion, die ihm die
//! Hülle gibt.

use super::{bildart, text, Neuer};
use crate::{Ergebnis, Fehler};
use serde::Deserialize;
use std::collections::HashMap;

const API: &str = "https://de.wikipedia.org/w/api.php?action=query&format=json&formatversion=2";
const SEITE: &str = "https://de.wikipedia.org/wiki/";
/// So viele Bilder kommen je Artikel mit
const BILDER: usize = 4;
/// Kleinere Dateien sind Platzhalter
const MINDEST_BYTES: usize = 2000;

/// Breite, in der die Bilder kommen. Die Wikipedia hält sie fertig vor; Originale gibt sie nur gedrosselt her.
const BREITE: &str = "1920";
/// Antwort von `Laden`, wenn es die Adresse nicht mehr gibt
pub const FEHLT: &str = "nicht gefunden";

/// Lädt den Inhalt einer Adresse
pub type Laden<'a> = &'a dyn Fn(&str) -> Result<Vec<u8>, String>;

#[derive(Deserialize)]
struct Antwort {
    query: Option<Abfrage>,
    #[serde(rename = "continue")]
    weiter: Option<Weiter>,
}
#[derive(Deserialize)]
struct Weiter {
    cmcontinue: Option<String>,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Abfrage {
    pages: Vec<Seite>,
    search: Vec<Titel>,
    categorymembers: Vec<Titel>,
}
#[derive(Deserialize)]
struct Titel {
    title: String,
}
#[derive(Default, Deserialize)]
#[serde(default)]
struct Seite {
    title: String,
    missing: bool,
    extract: String,
    fullurl: String,
    original: Option<Bildquelle>,
    thumbnail: Option<Bildquelle>,
    images: Vec<Titel>,
    pageprops: HashMap<String, serde_json::Value>,
    imageinfo: Vec<Bildangabe>,
}
#[derive(Deserialize)]
struct Bildquelle {
    source: String,
}
#[derive(Deserialize)]
struct Bildangabe {
    url: String,
    thumburl: Option<String>,
}

struct Bild {
    /// Dateiname des Originals, daran sind Doppel zu erkennen
    datei: String,
    adresse: String,
}
impl Bild {
    fn neu(original: &str, fertig: Option<String>) -> Self {
        let pfad = original.split('?').next().unwrap_or(original);
        let datei = pfad.rsplit('/').next().unwrap_or_default().to_lowercase();
        Self { datei, adresse: fertig.unwrap_or_else(|| original.to_string()) }
    }
}

fn fragen(laden: Laden, angaben: &[(&str, &str)]) -> Ergebnis<Antwort> {
    let adresse = angaben.iter().fold(API.to_string(), |a, (k, w)| format!("{a}&{k}={}", verschluesselt(w)));
    let roh = laden(&adresse).map_err(|e| Fehler::inhalt(format!("Wikipedia ist nicht erreichbar ({e})")))?;
    serde_json::from_slice(&roh).map_err(|_| Fehler::inhalt("Wikipedia hat unverständlich geantwortet"))
}

fn verschluesselt(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Holt einen Artikel mit seinen Bildern.
pub fn artikel(titel: &str, laden: Laden) -> Ergebnis<Neuer> {
    let antwort = fragen(
        laden,
        &[
            ("redirects", "1"),
            ("titles", titel),
            ("prop", "extracts|info|pageimages|images|pageprops"),
            ("explaintext", "1"),
            ("exsectionformat", "wiki"),
            ("inprop", "url"),
            ("piprop", "original|thumbnail"),
            ("pithumbsize", BREITE),
            ("imlimit", "60"),
            ("ppprop", "disambiguation"),
        ],
    )?;
    let seite = antwort.query.and_then(|q| q.pages.into_iter().next()).filter(|s| !s.missing && !s.extract.is_empty());
    let seite = seite.ok_or_else(|| Fehler::inhalt(format!("Zu \"{titel}\" gibt es keinen Artikel")))?;
    if seite.pageprops.contains_key("disambiguation") {
        return Err(Fehler::inhalt(format!("\"{titel}\" hat mehrere Bedeutungen, bitte genauer angeben")));
    }
    let fertig = seite.thumbnail.map(|b| b.source);
    let mut angebot: Vec<Bild> = seite.original.iter().map(|b| Bild::neu(&b.source, fertig.clone())).collect();
    // Ohne Bilderliste bleibt es beim ersten Bild; der Text ist wichtiger
    let weitere = weitere_bilder(&seite.images, laden);
    let mut unvollstaendig = weitere.is_err();
    angebot.extend(weitere.unwrap_or_default());
    let mut gesehen: Vec<String> = Vec::new();
    let mut bilder = Vec::new();
    for Bild { datei, adresse } in angebot {
        if bilder.len() == BILDER || gesehen.contains(&datei) {
            continue;
        }
        gesehen.push(datei);
        let inhalt = match laden(&adresse) {
            Ok(inhalt) => inhalt,
            Err(grund) => {
                unvollstaendig |= grund != FEHLT;
                continue;
            }
        };
        if let Some(endung) = bildart(&inhalt).filter(|e| inhalt.len() > MINDEST_BYTES || *e == "svg") {
            bilder.push((format!("bild{}.{endung}", bilder.len() + 1), inhalt));
        }
    }
    let namen: Vec<String> = bilder.iter().map(|b| b.0.clone()).collect();
    let adresse = if seite.fullurl.is_empty() {
        format!("{SEITE}{}", verschluesselt(&seite.title.replace(' ', "_")))
    } else {
        seite.fullurl
    };
    Ok(Neuer {
        markdown: text::markdown(&seite.title, &seite.extract, &namen, &adresse),
        titel: seite.title,
        adresse,
        bilder,
        unvollstaendig,
    })
}

fn weitere_bilder(liste: &[Titel], laden: Laden) -> Ergebnis<Vec<Bild>> {
    let titel: Vec<&str> =
        liste.iter().map(|b| b.title.as_str()).filter(|t| ist_inhaltsbild(t)).take(3 * BILDER).collect();
    if titel.is_empty() {
        return Ok(Vec::new());
    }
    let antwort = fragen(
        laden,
        &[("titles", &titel.join("|")), ("prop", "imageinfo"), ("iiprop", "url"), ("iiurlwidth", BREITE)],
    )?;
    let mut nach_titel: HashMap<String, Bild> = antwort
        .query
        .unwrap_or_default()
        .pages
        .into_iter()
        .filter_map(|s| {
            let angabe = s.imageinfo.into_iter().next()?;
            Some((s.title, Bild::neu(&angabe.url, angabe.thumburl)))
        })
        .collect();
    Ok(titel.iter().filter_map(|t| nach_titel.remove(*t)).collect())
}

/// Fotos und Zeichnungen ja; Symbole, Wappen und Lagekarten nein
fn ist_inhaltsbild(titel: &str) -> bool {
    const NICHT: [&str; 26] = [
        "logo",
        "wikidata",
        "edit-",
        "oojs",
        "ambox",
        "question_book",
        "disambig",
        "symbol",
        "icon",
        "wiktionary",
        "wikisource",
        "speakerlink",
        "red_pog",
        "location_map",
        "locator",
        "flag_of",
        "wappen",
        "gnome",
        "crystal",
        "nuvola",
        "folder",
        "increase",
        "decrease",
        "star_full",
        "star_empty",
        "padlock",
    ];
    let t = titel.to_lowercase().replace(' ', "_");
    [".jpg", ".jpeg", ".png"].iter().any(|e| t.ends_with(e)) && !NICHT.iter().any(|n| t.contains(n))
}

/// Volltextsuche, liefert Titel
pub fn suchen(text: &str, laden: Laden) -> Ergebnis<Vec<String>> {
    let angaben = [("list", "search"), ("srsearch", text), ("srnamespace", "0"), ("srlimit", "25")];
    let treffer = fragen(laden, &angaben)?.query.unwrap_or_default().search;
    Ok(treffer.into_iter().map(|t| t.title).collect())
}

/// Titel aller Artikel einer Kategorie
pub fn kategorie(name: &str, hoechstens: usize, laden: Laden) -> Ergebnis<Vec<String>> {
    let kategorie = format!("Kategorie:{name}");
    let mut titel: Vec<String> = Vec::new();
    let mut weiter: Option<String> = None;
    loop {
        let mut angaben = vec![
            ("list", "categorymembers"),
            ("cmtitle", kategorie.as_str()),
            ("cmnamespace", "0"),
            ("cmtype", "page"),
            ("cmlimit", "500"),
        ];
        angaben.extend(weiter.as_deref().map(|w| ("cmcontinue", w)));
        let antwort = fragen(laden, &angaben)?;
        titel.extend(antwort.query.unwrap_or_default().categorymembers.into_iter().map(|t| t.title));
        weiter = antwort.weiter.and_then(|w| w.cmcontinue);
        if weiter.is_none() || titel.len() >= hoechstens {
            titel.truncate(hoechstens);
            return Ok(titel);
        }
    }
}

/// Titel aus einer Eingabe: ein Verweis auf die Wikipedia oder der Titel selbst
pub fn titel_aus(eingabe: &str) -> String {
    let e = eingabe.trim();
    let Some((davor, danach)) = e.split_once("/wiki/") else { return e.to_string() };
    if !davor.contains("wikipedia.org") {
        return e.to_string();
    }
    let roh = danach.split(['?', '#']).next().unwrap_or(danach);
    entschluesselt(roh).replace('_', " ")
}

/// Löst Zeichen der Form %C3 in Adressen auf.
pub fn entschluesselt(text: &str) -> String {
    let b = text.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let zahl =
            (b[i] == b'%').then(|| text.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        aus.push(zahl.unwrap_or(b[i]));
        i += if zahl.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&aus).into_owned()
}

#[cfg(test)]
mod pruefung {
    use super::*;

    fn foto() -> Vec<u8> {
        [vec![0xff, 0xd8, 0xff], vec![0; 3000]].concat()
    }

    #[test]
    fn artikel_mit_bildern_ohne_doppel() {
        let laden = |a: &str| -> Result<Vec<u8>, String> {
            if a.contains("prop=imageinfo") {
                assert!(!a.contains("Logo"), "Symbole werden gar nicht erst gefragt");
                return Ok(br#"{"query":{"pages":[{"title":"Datei:B.png","imageinfo":[{"url":"https://m/B.png","thumburl":"https://t/1920px-B.png"}]},
                    {"title":"Datei:A.jpg","imageinfo":[{"url":"https://m/A.jpg?von=x"}]}]}}"#
                    .to_vec());
            }
            if a.starts_with(API) {
                assert!(a.contains("titles=Wega%20%28Stern%29"), "{a}");
                return Ok(r#"{"query":{"pages":[{"title":"Wega","extract":"Stern.","fullurl":"https://w/Wega",
                    "original":{"source":"https://m/A.jpg?von=y"},"thumbnail":{"source":"https://t/1920px-A.jpg"},"images":[{"title":"Datei:A.jpg"},
                    {"title":"Datei:Commons-Logo.png"},{"title":"Datei:B.png"}]}]}}"#
                    .into());
            }
            assert!(a.starts_with("https://t/1920px-"), "nie das große Original: {a}");
            Ok(foto())
        };
        let a = artikel("Wega (Stern)", &laden).unwrap();
        assert_eq!((a.titel.as_str(), a.adresse.as_str()), ("Wega", "https://w/Wega"));
        assert_eq!(a.bilder.iter().map(|b| b.0.as_str()).collect::<Vec<_>>(), ["bild1.jpg", "bild2.jpg"]);
        assert!(!a.unvollstaendig);

        let gedrosselt = |a: &str| if a.starts_with(API) { laden(a) } else { Err("zu viele Anfragen".into()) };
        assert!(artikel("Wega (Stern)", &gedrosselt).unwrap().unvollstaendig);
        let geloescht = |a: &str| if a.starts_with(API) { laden(a) } else { Err(FEHLT.into()) };
        assert!(!artikel("Wega (Stern)", &geloescht).unwrap().unvollstaendig);
    }

    #[test]
    fn klare_worte_wenn_es_nichts_gibt() {
        let mit = |antwort: &'static str| {
            artikel("Mars", &move |_| Ok(antwort.into())).err().map(|e| e.to_string()).unwrap_or_default()
        };
        assert!(mit(r#"{"query":{"pages":[{"title":"Mars","missing":true}]}}"#).contains("keinen Artikel"));
        assert!(mit(r#"{"query":{"pages":[{"title":"Mars","extract":"x","pageprops":{"disambiguation":""}}]}}"#)
            .contains("mehrere Bedeutungen"));
        assert!(mit("<html>").contains("unverständlich"));
        let ohne_netz = artikel("Mars", &|_| Err("offline".into())).err().unwrap().to_string();
        assert!(ohne_netz.contains("nicht erreichbar"));
    }

    #[test]
    fn kategorie_blaettert_bis_zum_ende() {
        let laden = |a: &str| -> Result<Vec<u8>, String> {
            Ok(if a.contains("cmcontinue=x%7Cy") {
                br#"{"query":{"categorymembers":[{"title":"C"}]}}"#.to_vec()
            } else {
                br#"{"continue":{"cmcontinue":"x|y"},"query":{"categorymembers":[{"title":"A"},{"title":"B"}]}}"#
                    .to_vec()
            })
        };
        assert_eq!(kategorie("Galaxie", 300, &laden).unwrap(), ["A", "B", "C"]);
        assert_eq!(kategorie("Galaxie", 2, &laden).unwrap(), ["A", "B"]);
    }

    #[test]
    fn titel_aus_verweis_oder_text() {
        assert_eq!(titel_aus(" https://de.wikipedia.org/wiki/Wei%C3%9Fer_Zwerg#Lage "), "Weißer Zwerg");
        assert_eq!(titel_aus("Etamin"), "Etamin");
        assert_eq!(titel_aus("100% klar"), "100% klar");
    }
}
