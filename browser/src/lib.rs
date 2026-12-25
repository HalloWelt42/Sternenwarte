//! Der Himmel des Kerns für den Browser. Er beantwortet dieselben Fragen wie die Befehle der Mac-App
//! (app/src-tauri/src/befehle.rs), mit denselben Namen und Werten, und lässt alles weg, was Dateien oder das Netz braucht.
//!
//! Frage und Antwort gehen als JSON durch den Speicher: Der Browser holt sich mit `platz` einen Abschnitt, schreibt die
//! Frage hinein, ruft `fragen` und liest die Antwort an der zurückgegebenen Stelle.

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use sternenwarte_kern::himmel::katalog::{Katalog, Objekt};
use sternenwarte_kern::himmel::nacht::{nacht, Ziel};
use sternenwarte_kern::himmel::optik::{Instrument, Objektfilter};
use sternenwarte_kern::himmel::vorschlag::nachtplan;
use sternenwarte_kern::himmel::{himmelslage, zeilen, Ort};

#[derive(Deserialize)]
struct Augenblick {
    zeit: f64,
    ort: Ort,
}
#[derive(Deserialize)]
struct Liste {
    suche: String,
    filter: Objektfilter,
    zeit: f64,
    ort: Ort,
    wolken: Option<f64>,
}
#[derive(Deserialize)]
struct Verlauf {
    ziel: Ziel,
    ort: Ort,
    von: f64,
    zeit: f64,
}
#[derive(Deserialize)]
struct Plan {
    filter: Objektfilter,
    instrument: Instrument,
    ort: Ort,
    mittag: f64,
    zeit: f64,
}
#[derive(Deserialize)]
struct Optik {
    instrument: Instrument,
}

fn lesen<T: DeserializeOwned>(werte: Value) -> Result<T, String> {
    serde_json::from_value(werte).map_err(|e| e.to_string())
}

/// Antwortet auf einen Befehl. Sterne kennt hier nur der Katalog; das große Verzeichnis wäre für unterwegs zu schwer.
pub fn antworten(befehl: &str, werte: Value) -> Result<Value, String> {
    let objekte = &Katalog::eingebaut().objekte;
    let antwort = match befehl {
        "instrumente" => json!(Instrument::vorgaben()),
        "himmelslage" => {
            let w: Augenblick = lesen(werte)?;
            json!(himmelslage(w.zeit, w.ort))
        }
        "zeilen" => {
            let w: Liste = lesen(werte)?;
            if w.suche.trim().is_empty() {
                json!(zeilen(objekte, &w.filter, w.zeit, w.ort, w.wolken))
            } else {
                // Wer etwas beim Namen nennt, will es sehen, auch wenn der Filter es sonst ausblendet
                let offen = Objektfilter { alles: true, ..w.filter };
                let treffer: Vec<Objekt> = Katalog::eingebaut().suchen(&w.suche).into_iter().cloned().collect();
                json!(zeilen(&treffer, &offen, w.zeit, w.ort, w.wolken))
            }
        }
        "nacht" => {
            let w: Verlauf = lesen(werte)?;
            json!(nacht(w.ziel, w.ort, w.von, w.zeit))
        }
        "nachtplan" => {
            let w: Plan = lesen(werte)?;
            json!(nachtplan(objekte, &w.filter, &w.instrument.sichtfeld(), w.ort, w.mittag, w.zeit))
        }
        "optik" => {
            let w: Optik = lesen(werte)?;
            json!((w.instrument.sichtfeld(), Objektfilter::passend(&w.instrument)))
        }
        _ => return Err(format!("Den Befehl \"{befehl}\" gibt es im Browser nicht")),
    };
    Ok(antwort)
}

#[derive(Deserialize)]
struct Frage {
    befehl: String,
    #[serde(default)]
    werte: Value,
}

fn beantworten(frage: &[u8]) -> Value {
    let antwort =
        serde_json::from_slice::<Frage>(frage).map_err(|e| e.to_string()).and_then(|f| antworten(&f.befehl, f.werte));
    match antwort {
        Ok(wert) => json!({ "gut": wert }),
        Err(grund) => json!({ "fehler": grund }),
    }
}

/// Gibt einen Abschnitt des Speichers her. Er gehört dem Browser, bis er ihn mit `fragen` oder `frei` zurückgibt.
#[no_mangle]
pub extern "C" fn platz(laenge: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; laenge].into_boxed_slice()).cast()
}

/// # Safety
/// `stelle` und `laenge` müssen aus `platz` oder aus einer Antwort von `fragen` stammen und dürfen danach nicht mehr
/// benutzt werden.
#[no_mangle]
pub unsafe extern "C" fn frei(stelle: *mut u8, laenge: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(stelle, laenge)));
}

/// Nimmt die Frage an sich und gibt Stelle und Länge der Antwort zurück, die Stelle in den oberen 32 Bit.
///
/// # Safety
/// `stelle` und `laenge` müssen aus `platz` stammen.
#[no_mangle]
pub unsafe extern "C" fn fragen(stelle: *mut u8, laenge: usize) -> u64 {
    let frage = Box::from_raw(std::ptr::slice_from_raw_parts_mut(stelle, laenge));
    let antwort = beantworten(&frage).to_string().into_bytes().into_boxed_slice();
    let laenge = antwort.len() as u64;
    ((Box::into_raw(antwort).cast::<u8>() as u64) << 32) | laenge
}

#[cfg(test)]
mod pruefung {
    use super::*;

    const ORT: Value = Value::Null;
    fn berlin() -> Value {
        json!({ "breite": 52.52, "laenge": 13.41 })
    }
    /// 25. Dezember 2026, 21 Uhr MEZ
    const ABEND: f64 = 1_798_228_800_000.0;

    #[test]
    fn beantwortet_was_die_oberflaeche_fragt() {
        let instrument = antworten("instrumente", ORT).unwrap()[0].clone();
        let optik = antworten("optik", json!({ "instrument": instrument })).unwrap();
        let filter = &optik[1];
        let lage = antworten("himmelslage", json!({ "zeit": ABEND, "ort": berlin() })).unwrap();
        assert!(lage["sonnenblick"]["hoehe"].as_f64().unwrap() < -18.0);
        let suche =
            |text: &str| json!({ "suche": text, "filter": filter, "zeit": ABEND, "ort": berlin(), "wolken": null });
        assert!(antworten("zeilen", suche("")).unwrap().as_array().unwrap().len() > 150);
        assert_eq!(antworten("zeilen", suche("M 42")).unwrap()[0]["objekt"]["name"], "Orionnebel");
        let plan = json!({ "filter": filter, "instrument": instrument, "ort": berlin(), "mittag": ABEND - 32_400_000.0, "zeit": ABEND });
        assert!(!antworten("nachtplan", plan).unwrap()["ziele"].as_array().unwrap().is_empty());
        let nacht = json!({ "ziel": { "art": "mond" }, "ort": berlin(), "von": ABEND - 32_400_000.0, "zeit": ABEND });
        assert_eq!(antworten("nacht", nacht).unwrap()["ziel"].as_array().unwrap().len(), 145);
    }

    #[test]
    fn unbekanntes_ist_ein_fehler_und_kein_absturz() {
        assert!(beantworten(br#"{"befehl":"stapeln"}"#)["fehler"].is_string());
        assert!(beantworten(br#"{"befehl":"nacht","werte":{}}"#)["fehler"].is_string());
        assert!(beantworten(b"kein JSON")["fehler"].is_string());
    }
}
