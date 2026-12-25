//! Befehle der Oberfläche. Sie prüfen Eingaben und geben sie weiter; gerechnet wird im Kern.

use crate::ablage::Ablage;
use crate::vertrag::*;
use crate::werkstatt::{self, Quelle, Werkstatt};
use crate::wissen::Wissen;
use crate::{mac, netz};
use std::path::{Path, PathBuf};
use sternenwarte_kern::ausgabe::{self, Ausrichtung, Dateiart};
use sternenwarte_kern::entwickeln::{stile, Entwicklung, Tafel, TAFEL};
use sternenwarte_kern::himmel::katalog::{self, sternbilder, Katalog, Objekt, Sternkatalog};
use sternenwarte_kern::himmel::nacht::{Nacht, Ziel};
use sternenwarte_kern::himmel::optik::{Instrument, Objektfilter, Sichtfeld};
use sternenwarte_kern::himmel::vorschlag::{self, Nachtplan};
use sternenwarte_kern::himmel::{self, Himmelslage, Ort, Zeile};
use sternenwarte_kern::ordner::import::Importbericht;
use sternenwarte_kern::ordner::{self, Aufnahme};
use sternenwarte_kern::panorama::panoramen;
use sternenwarte_kern::stapeln::Stapelwahl;
use sternenwarte_kern::wiki::{quelle as wikiquelle, Eintrag};
use tauri::ipc::{Channel, Response};
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

type Antwort<T> = Result<T, String>;

fn text(fehler: impl ToString) -> String {
    fehler.to_string()
}

#[tauri::command(async)]
pub fn anfang(app: AppHandle, ablage: State<Ablage>) -> Anfang {
    Anfang {
        version: app.package_info().version.to_string(),
        einstellungen: ablage.einstellungen(),
        instrumente: Instrument::vorgaben(),
        stile: stile(),
        objekte: Katalog::eingebaut().objekte.clone(),
        sternbilder: sternbilder().to_vec(),
        sternnamen: Sternkatalog::eingebaut().helle_namen(3.0),
    }
}

#[tauri::command(async)]
pub fn einstellungen_setzen(ablage: State<Ablage>, werte: Einstellungen) -> Antwort<()> {
    ablage.setzen(werte)
}

// Aufnahmen

fn arbeitsordner(ablage: &Ablage) -> Antwort<PathBuf> {
    ablage.einstellungen().arbeitsordner.ok_or_else(|| "Noch kein Arbeitsordner gewählt".into())
}

fn zeile(aufnahme: Aufnahme) -> Aufnahmezeile {
    let objekt = Katalog::eingebaut().aufloesen(&aufnahme.ziel).cloned();
    let name = match (&objekt, aufnahme.ziel.as_str()) {
        (Some(o), _) => o.name.clone(),
        (None, "") if aufnahme.weitwinkel() => "Weitwinkel".into(),
        (None, "") => "Ohne Ziel".into(),
        (None, "Moon") => "Mond".into(),
        (None, "Sun") => "Sonne".into(),
        (None, ziel) => ziel.into(),
    };
    Aufnahmezeile { nah: aufnahme.ist_mond_oder_planet(), name, objekt, aufnahme }
}

#[tauri::command(async)]
pub fn bestand(ablage: State<Ablage>) -> Bestand {
    let Ok(wurzel) = arbeitsordner(&ablage) else {
        return Bestand { aufnahmen: Vec::new(), panoramen: Vec::new(), leer: None };
    };
    let (aufnahmen, panoramen) = (ordner::aufnahmen(&wurzel), panoramen(&wurzel));
    let leer = (aufnahmen.is_empty() && panoramen.is_empty()).then(|| ordner::warum_leer(&wurzel));
    Bestand { aufnahmen: aufnahmen.into_iter().map(zeile).collect(), panoramen, leer }
}

/// Lässt einen Ordner wählen. Gemerkt wird er erst von der Oberfläche.
#[tauri::command(async)]
pub fn ordner_waehlen(app: AppHandle, ablage: State<Ablage>, art: Ordnerart) -> Option<PathBuf> {
    #[cfg(feature = "pruefstand")]
    if let Some(p) = crate::pruefstand::gewaehlt() {
        return Some(p);
    }
    let e = ablage.einstellungen();
    let (titel, bisher) = match art {
        Ordnerart::Arbeitsordner => ("Arbeitsordner wählen", e.arbeitsordner),
        Ordnerart::Quelle => ("Woher sollen die Aufnahmen kommen?", e.quelle.or_else(teleskop)),
    };
    let mut dialog = app.dialog().file().set_title(titel).set_can_create_directories(true);
    if let Some(p) = bisher.filter(|p| p.is_dir()) {
        dialog = dialog.set_directory(p);
    }
    dialog.blocking_pick_folder()?.into_path().ok()
}

/// Angeschlossener Datenträger mit Aufnahmen des Teleskops
fn teleskop() -> Option<PathBuf> {
    let mut alle = std::fs::read_dir("/Volumes").ok()?.flatten().map(|e| e.path());
    // Das Systemlaufwerk ist dort nur ein Verweis
    alle.find(|p| !p.is_symlink() && (p.join("Astronomy").is_dir() || p.join("DWARF_3/Astronomy").is_dir()))
}

#[tauri::command(async)]
pub fn teleskop_suchen() -> Option<PathBuf> {
    teleskop()
}

#[tauri::command(async)]
pub fn importieren(
    ablage: State<Ablage>,
    werkstatt: State<Werkstatt>,
    quelle: PathBuf,
    kanal: Channel<Fortschritt>,
) -> Antwort<Importbericht> {
    let ziel = arbeitsordner(&ablage)?;
    werkstatt.ausfuehren(Vorgang::Import, &kanal, |s| ordner::import::importieren(&quelle, &ziel, s).map_err(text))
}

#[tauri::command]
pub fn abbrechen(werkstatt: State<Werkstatt>, vorgang: Vorgang) {
    werkstatt.abbrechen(vorgang);
}

// Dunkelkammer

fn quelle(text: &str) -> Antwort<Quelle> {
    Quelle::aus(text).ok_or_else(|| "Dieses Bild gibt es nicht".into())
}

#[tauri::command(async)]
pub fn bild_laden(ablage: State<Ablage>, werkstatt: State<Werkstatt>, bild: String) -> Antwort<Bildstand> {
    Ok(werkstatt.laden(quelle(&bild)?, &arbeitsordner(&ablage)?).map_err(text)?.stand.clone())
}

/// Tafel für die Ansicht als Folge von f32: Anteil überbelichteter Pixel, Verteilung (128 Werte), dann je Eintrag der
/// Tafel Rot, Grün, Blau und eine 1
#[tauri::command(async)]
pub fn entwickeln(
    ablage: State<Ablage>,
    werkstatt: State<Werkstatt>,
    bild: String,
    werte: Entwicklung,
) -> Antwort<Response> {
    let geladen = werkstatt.laden(quelle(&bild)?, &arbeitsordner(&ablage)?).map_err(text)?;
    let tafel = Tafel::neu(&geladen.grund, &werte);
    let kanal = |k: usize| &tafel.werte[k.min(tafel.werte.len() - 1)];
    let eintraege = (0..TAFEL).flat_map(|i| [kanal(0)[i], kanal(1)[i], kanal(2)[i], 1.0]);
    let anteil = tafel.ueberbelichtet(&geladen.bild) as f32;
    let alle = std::iter::once(anteil).chain(tafel.verteilung.iter().copied()).chain(eintraege);
    Ok(Response::new(alle.flat_map(f32::to_le_bytes).collect::<Vec<u8>>()))
}

/// Fragt nach dem Ziel und sichert das Bild. `None`, wenn der Nutzer abbricht.
#[tauri::command(async)]
pub fn exportieren(
    app: AppHandle,
    ablage: State<Ablage>,
    werkstatt: State<Werkstatt>,
    bild: String,
    werte: Entwicklung,
    ausrichtung: Ausrichtung,
    name: String,
) -> Antwort<Option<PathBuf>> {
    let geladen = werkstatt.laden(quelle(&bild)?, &arbeitsordner(&ablage)?).map_err(text)?;
    let Some(mut ziel) = exportziel(&app, &name) else { return Ok(None) };
    if Dateiart::aus(&ziel).is_none() {
        ziel.as_mut_os_string().push(".png");
    }
    ausgabe::sichern(&geladen.bild, &Tafel::neu(&geladen.grund, &werte), ausrichtung, &ziel).map_err(text)?;
    Ok(Some(ziel))
}

fn exportziel(app: &AppHandle, name: &str) -> Option<PathBuf> {
    #[cfg(feature = "pruefstand")]
    if let Some(p) = crate::pruefstand::gewaehlt() {
        return Some(p);
    }
    let sauber: String = name.chars().map(|z| if matches!(z, '/' | ':') { '-' } else { z }).collect();
    app.dialog()
        .file()
        .set_title("Bild exportieren")
        .set_file_name(format!("{sauber}.png"))
        .add_filter("PNG, TIFF oder JPEG", &["png", "tif", "tiff", "jpg", "jpeg"])
        .blocking_save_file()?
        .into_path()
        .ok()
}

#[tauri::command(async)]
pub fn stapeln(
    ablage: State<Ablage>,
    werkstatt: State<Werkstatt>,
    kennung: String,
    wahl: Stapelwahl,
    kanal: Channel<Fortschritt>,
) -> Antwort<Bildstand> {
    let aufnahme = werkstatt::aufnahme(&arbeitsordner(&ablage)?, &kennung).ok_or("Diese Aufnahme ist nicht mehr da")?;
    let stapel = werkstatt.ausfuehren(Vorgang::Stapeln, &kanal, |s| {
        sternenwarte_kern::stapeln::stapeln(&aufnahme, &wahl, s).map_err(text)
    })?;
    Ok(werkstatt.stapel_ablegen(kennung, stapel))
}

// Himmel

#[tauri::command]
pub fn himmelslage(zeit: f64, ort: Ort) -> Himmelslage {
    himmel::himmelslage(zeit, ort)
}

/// Objekte mit Höhe und Aussicht: ohne Suchtext der Katalog, sonst die Treffer samt Sternen
#[tauri::command(async)]
pub fn zeilen(suche: String, filter: Objektfilter, zeit: f64, ort: Ort, wolken: Option<f64>) -> Vec<Zeile> {
    if suche.trim().is_empty() {
        return himmel::zeilen(&Katalog::eingebaut().objekte, &filter, zeit, ort, wolken);
    }
    // Wer etwas beim Namen nennt, will es sehen, auch wenn der Filter es sonst ausblendet
    let offen = Objektfilter { alles: true, ..filter };
    himmel::zeilen(&katalog::suchen(&suche, 60), &offen, zeit, ort, wolken)
}

#[tauri::command(async)]
pub fn nacht(ziel: Ziel, ort: Ort, von: f64, zeit: f64) -> Nacht {
    himmel::nacht::nacht(ziel, ort, von, zeit)
}

/// Lohnende Ziele der laufenden oder nächsten Nacht
#[tauri::command(async)]
pub fn nachtplan(filter: Objektfilter, instrument: Instrument, ort: Ort, mittag: f64, zeit: f64) -> Nachtplan {
    vorschlag::nachtplan(&Katalog::eingebaut().objekte, &filter, &instrument.sichtfeld(), ort, mittag, zeit)
}

#[tauri::command]
pub fn stern(nummer: usize) -> Option<Objekt> {
    Sternkatalog::eingebaut().objekt(nummer)
}

/// Sichtfeld eines Instruments und der Filter, der dazu passt
#[tauri::command]
pub fn optik(instrument: Instrument) -> (Sichtfeld, Objektfilter) {
    (instrument.sichtfeld(), Objektfilter::passend(&instrument))
}

#[tauri::command(async)]
pub fn wetter(ort: Ort) -> Antwort<Wetter> {
    netz::wetter(ort)
}

// Wissen

#[tauri::command(async)]
pub fn wissenstitel(ablage: State<Ablage>, wissen: State<Wissen>) -> Vec<String> {
    wissen.titel(&ablage)
}

#[tauri::command(async)]
pub fn wissenstitel_nachladen(
    ablage: State<Ablage>,
    wissen: State<Wissen>,
    werkstatt: State<Werkstatt>,
    kanal: Channel<Fortschritt>,
) -> Antwort<Vec<String>> {
    werkstatt.ausfuehren(Vorgang::Titel, &kanal, |s| wissen.titel_nachladen(&ablage, s))
}

#[tauri::command(async)]
pub fn wissen_suchen(suche: String) -> Antwort<Vec<String>> {
    wikiquelle::suchen(&suche, &netz::laden).map_err(text)
}

/// Gespeicherter Artikel; mit `holen` kommt er vorher frisch aus der Wikipedia.
#[tauri::command(async)]
pub fn artikel(ablage: State<Ablage>, wissen: State<Wissen>, schluessel: String, holen: bool) -> Antwort<Artikelstand> {
    if holen {
        wissen.holen(&ablage, &schluessel)?;
    }
    Ok(wissen.stand(&ablage, &schluessel))
}

#[tauri::command(async)]
pub fn artikel_liste(ablage: State<Ablage>) -> Vec<Eintrag> {
    ablage.wissensordner().alle()
}

/// Legt einen gespeicherten Artikel in den Papierkorb.
#[tauri::command(async)]
pub fn artikel_entfernen(ablage: State<Ablage>, schluessel: String) -> Antwort<()> {
    let ordner = ablage.wissensordner().ordner(&schluessel);
    if ordner.is_dir() {
        mac::in_den_papierkorb(&ordner)?;
    }
    Ok(())
}

/// Titel aus einem Verweis oder einer Eingabe
#[tauri::command]
pub fn artikel_verweis(eingabe: String) -> String {
    wikiquelle::titel_aus(&eingabe)
}

/// Lädt ein Bild von einer Adresse in den Ordner des Artikels und gibt den Dateinamen zurück.
#[tauri::command(async)]
pub fn artikel_bild(ablage: State<Ablage>, schluessel: String, adresse: String) -> Antwort<String> {
    let adresse = adresse.trim();
    if !adresse.starts_with("https://") && !adresse.starts_with("http://") {
        return Err("Die Adresse beginnt nicht mit https://".into());
    }
    let inhalt = netz::laden(adresse).map_err(|e| format!("Das Bild ließ sich nicht laden: {e}"))?;
    let datei = ablage.wissensordner().eigenes_ablegen(&schluessel, &inhalt).map_err(text)?;
    Ok(datei.file_name().unwrap_or_default().to_string_lossy().into_owned())
}

#[tauri::command(async)]
pub fn artikel_sammeln(
    ablage: State<Ablage>,
    wissen: State<Wissen>,
    werkstatt: State<Werkstatt>,
    je_art: Option<u32>,
    kanal: Channel<Fortschritt>,
) -> Antwort<Sammelbericht> {
    werkstatt.ausfuehren(Vorgang::Sammeln, &kanal, |s| wissen.sammeln(&ablage, je_art, s))
}

#[tauri::command]
pub fn im_finder(pfad: PathBuf) -> Antwort<()> {
    if !Path::new(&pfad).exists() {
        return Err("Das ist nicht mehr da".into());
    }
    mac::im_finder(&pfad);
    Ok(())
}

#[tauri::command]
pub fn im_browser(adresse: String) -> Antwort<()> {
    if !adresse.starts_with("https://") {
        return Err("Nur Adressen mit https:// werden geöffnet".into());
    }
    mac::im_browser(&adresse);
    Ok(())
}
