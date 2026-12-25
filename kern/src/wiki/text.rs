//! Artikeltext: vom Klartext der Wikipedia zu Markdown und von dort zu Absätzen für die Anzeige.

use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "vertrag", derive(ts_rs::TS), ts(export))]
#[serde(tag = "art", rename_all = "camelCase")]
pub enum Absatz {
    Titel { stufe: u8, text: String },
    Text { text: String },
    Bild { datei: String },
}

/// Baut den Artikel so zusammen, wie er in article.md steht.
pub fn markdown(titel: &str, klartext: &str, bilder: &[String], adresse: &str) -> String {
    let mut md = format!("# {titel}\n\n");
    if let Some(erstes) = bilder.first() {
        md += &format!("![{titel}]({erstes})\n\n");
    }
    md += &abschnitte(klartext);
    if bilder.len() > 1 {
        md += "\n\n## Weitere Bilder\n\n";
        for (i, b) in bilder.iter().enumerate().skip(1) {
            md += &format!("![Bild {} zu {titel}]({b})\n\n", i + 1);
        }
    }
    md + &format!("\n---\nQuelle: Wikipedia (CC BY-SA 4.0). Autoren siehe Artikel.\n{adresse}\n")
}

/// Macht aus "== Name ==" eine Überschrift.
fn abschnitte(klartext: &str) -> String {
    let zeilen = klartext.lines().map(|zeile| {
        let z = zeile.trim();
        let stufe = z.chars().take_while(|c| *c == '=').count();
        let name = z.trim_matches(|c| c == '=' || c == ' ');
        if stufe < 2 || !z.ends_with("==") || name.is_empty() {
            return zeile.to_string();
        }
        format!("\n{} {name}\n", "#".repeat(stufe.min(5)))
    });
    zeilen.collect::<Vec<_>>().join("\n")
}

/// Diese Abschnitte bestehen im Klartext nur aus Verweisen und bleiben leer oder unlesbar
const OHNE_WERT: [&str; 6] = ["Weblinks", "Einzelnachweise", "Literatur", "Siehe auch", "Anmerkungen", "Quellen"];

/// Zerlegt article.md für die Anzeige. Der Titel und die Quelle stehen in der Oberfläche schon an anderer Stelle, leere
/// Abschnitte fallen weg.
pub fn absaetze(markdown: &str) -> Vec<Absatz> {
    let mut alle: Vec<Absatz> = Vec::new();
    let mut ausgelassen: Option<u8> = None;
    for zeile in markdown.lines().map(str::trim).filter(|z| !z.is_empty()) {
        if zeile == "---" {
            break;
        }
        let stufe = zeile.chars().take_while(|c| *c == '#').count() as u8;
        if (1..=6).contains(&stufe) && zeile[stufe as usize..].starts_with(' ') {
            let text = zeile[stufe as usize..].trim();
            if ausgelassen.is_some_and(|s| stufe > s) {
                continue;
            }
            ausgelassen = OHNE_WERT.contains(&text).then_some(stufe);
            if stufe > 1 && ausgelassen.is_none() {
                leere_titel_entfernen(&mut alle, stufe);
                alle.push(Absatz::Titel { stufe, text: text.into() });
            }
        } else if let Some(datei) = bilddatei(zeile) {
            alle.push(Absatz::Bild { datei: datei.into() });
        } else if ausgelassen.is_none() {
            alle.push(Absatz::Text { text: zeile.into() });
        }
    }
    leere_titel_entfernen(&mut alle, 0);
    alle
}

/// Titel ohne Text dahinter, sofern der nächste nicht darunter gehört
fn leere_titel_entfernen(alle: &mut Vec<Absatz>, naechste: u8) {
    while matches!(alle.last(), Some(Absatz::Titel { stufe, .. }) if *stufe >= naechste) {
        alle.pop();
    }
}

fn bilddatei(zeile: &str) -> Option<&str> {
    let datei = zeile.strip_prefix("![")?.strip_suffix(')')?.rsplit_once("](")?.1;
    (!datei.contains('/')).then_some(datei)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn hin_und_zurueck() {
        let klartext = "Ein Stern.\n\n\n== Lage ==\n\n\n=== Leer ===\n\n== Aufbau ==\nHeiß. a == b\n\n== Weblinks ==\n\nCommons: Wega";
        let md = markdown("Wega", klartext, &["bild1.jpg".into(), "bild2.png".into()], "https://x");
        assert!(md.contains("\n## Lage\n") && md.contains("\n### Leer\n") && md.contains("CC BY-SA 4.0"));
        let text = |t: &str| Absatz::Text { text: t.into() };
        let bild = |t: &str| Absatz::Bild { datei: t.into() };
        let titel = |t: &str| Absatz::Titel { stufe: 2, text: t.into() };
        assert_eq!(
            absaetze(&md),
            [
                bild("bild1.jpg"),
                text("Ein Stern."),
                titel("Aufbau"),
                text("Heiß. a == b"),
                titel("Weitere Bilder"),
                bild("bild2.png")
            ]
        );
    }

    #[test]
    fn bilder_nur_aus_dem_eigenen_ordner() {
        assert_eq!(bilddatei("![x](bild1.jpg)"), Some("bild1.jpg"));
        assert_eq!(bilddatei("![x](../geheim.jpg)"), None);
        assert_eq!(bilddatei("![x](https://fremd/x.jpg)"), None);
    }
}
