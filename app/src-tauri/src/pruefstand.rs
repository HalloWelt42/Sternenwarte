//! Prüfstand: bedient die echte App von außen, für die Prüfungen in app/pruefung. Er gehört nie in die fertige App; nur
//! ein Bau mit dem Merkmal `pruefstand` hat ihn, und nur mit `STERNENWARTE_PRUEFSTAND` als Weg zu einem Unix-Domain-Socket.
//!
//! Je Verbindung eine Zeile JSON hinein und eine heraus.

use serde::Deserialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::{mpsc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, LogicalSize, Manager};

const FRIST: Duration = Duration::from_secs(20);

#[derive(Deserialize)]
#[serde(tag = "art", rename_all = "snake_case")]
enum Auftrag {
    /// Führt JavaScript aus und gibt den Wert zurück.
    Js {
        text: String,
    },
    /// Wählt einen Menüpunkt.
    Menue {
        kennung: String,
    },
    /// Das Fenster: Nummer im System und ob es zu sehen ist.
    Fenster,
    Groesse {
        breite: f64,
        hoehe: f64,
    },
    Maus {
        griff: Griff,
        x: f64,
        y: f64,
    },
    /// Der nächste Dialog zum Wählen oder Sichern antwortet das hier, ohne aufzugehen.
    Waehle {
        pfad: PathBuf,
    },
    Beenden,
}

static GEWAEHLT: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn gewaehlt() -> Option<PathBuf> {
    GEWAEHLT.lock().unwrap().take()
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Griff {
    Druecken,
    Ziehen,
    Loslassen,
}

pub fn starten(app: &AppHandle) {
    let Some(weg) = std::env::var_os("STERNENWARTE_PRUEFSTAND") else { return };
    let _ = std::fs::remove_file(&weg);
    let horcher = UnixListener::bind(&weg).expect("Prüfstand");
    let app = app.clone();
    std::thread::spawn(move || {
        for verbindung in horcher.incoming().flatten() {
            let app = app.clone();
            std::thread::spawn(move || bedienen(&app, verbindung));
        }
    });
}

fn bedienen(app: &AppHandle, mut verbindung: UnixStream) {
    let mut zeile = String::new();
    if BufReader::new(&verbindung).read_line(&mut zeile).is_err() {
        return;
    }
    let antwort = match serde_json::from_str(&zeile) {
        Ok(auftrag) => ausfuehren(app, auftrag),
        Err(fehler) => json!({ "fehler": fehler.to_string() }),
    };
    let _ = writeln!(verbindung, "{antwort}");
}

fn ausfuehren(app: &AppHandle, auftrag: Auftrag) -> Value {
    let (hin, her) = mpsc::channel();
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let app = &handle;
        let Some(fenster) = app.get_webview_window(crate::FENSTER) else {
            return drop(hin.send(json!({ "fehler": "kein Fenster" })));
        };
        let fertig = match auftrag {
            Auftrag::Js { text } => {
                // Die Antwort kommt später
                let _ = fenster.eval_with_callback(text, move |wert| {
                    let _ = hin.send(serde_json::from_str(&wert).unwrap_or(Value::Null));
                });
                return;
            }
            Auftrag::Menue { kennung } => {
                crate::menue::gewaehlt(app, &kennung);
                Value::Null
            }
            Auftrag::Fenster => json!({
                "nummer": crate::mac::nummer(&fenster),
                "sichtbar": fenster.is_visible().unwrap_or_default(),
            }),
            Auftrag::Groesse { breite, hoehe } => {
                let _ = fenster.set_size(LogicalSize::new(breite, hoehe));
                Value::Null
            }
            Auftrag::Maus { griff, x, y } => {
                // Drückt gerade jemand die echte Maustaste, hält WebKit auch die künstliche für gedrückt, und das Drücken
                // oder Loslassen ginge verloren. Dann versucht es die Prüfung gleich noch einmal.
                let belegt = objc2_app_kit::NSEvent::pressedMouseButtons() != 0;
                if belegt && !matches!(griff, Griff::Ziehen) {
                    return drop(hin.send(json!({ "belegt": true })));
                }
                crate::mac::maus(&fenster, griff, x, y);
                Value::Null
            }
            Auftrag::Waehle { pfad } => {
                *GEWAEHLT.lock().unwrap() = Some(pfad);
                Value::Null
            }
            Auftrag::Beenden => {
                app.exit(0);
                Value::Null
            }
        };
        let _ = hin.send(fertig);
    });
    her.recv_timeout(FRIST).unwrap_or_else(|_| json!({ "fehler": "keine Antwort" }))
}
