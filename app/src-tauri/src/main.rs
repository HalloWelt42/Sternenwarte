//! Mac-App der Sternenwarte: ein Fenster mit der Oberfläche, dahinter der Kern.
//!
//! - [`vertrag`]: was Hülle und Oberfläche austauschen
//! - [`befehle`], [`medien`], [`menue`]: Eingänge
//! - [`werkstatt`]: geladene und gestapelte Bilder, laufende Vorgänge
//! - [`wissen`]: Artikel sammeln
//! - [`netz`]: Wikipedia und Wetter
//! - [`ablage`]: Einstellungen und Ordner

mod ablage;
mod befehle;
mod mac;
mod medien;
mod menue;
mod netz;
#[cfg(feature = "pruefstand")]
mod pruefstand;
mod vertrag;
mod werkstatt;
mod wissen;

use ablage::Ablage;
use std::path::PathBuf;
use tauri::{AppHandle, LogicalPosition, Manager, TitleBarStyle, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_dialog::{DialogExt, MessageDialogButtons};
use werkstatt::Werkstatt;
use wissen::Wissen;

pub const FENSTER: &str = "haupt";
/// Ein eigener Ordner für alles, was die App ablegt; für Prüfungen, damit echte Einstellungen unberührt bleiben
const DATEN: &str = "STERNENWARTE_DATEN";

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .register_asynchronous_uri_scheme_protocol(medien::SCHEMA, |app, anfrage, antwort| {
            let app = app.app_handle().clone();
            std::thread::spawn(move || antwort.respond(medien::antworten(&app, anfrage.uri().path())));
        })
        .invoke_handler(tauri::generate_handler![
            befehle::anfang,
            befehle::einstellungen_setzen,
            befehle::bestand,
            befehle::ordner_waehlen,
            befehle::teleskop_suchen,
            befehle::importieren,
            befehle::abbrechen,
            befehle::bild_laden,
            befehle::entwickeln,
            befehle::exportieren,
            befehle::stapeln,
            befehle::himmelslage,
            befehle::zeilen,
            befehle::nacht,
            befehle::stern,
            befehle::optik,
            befehle::nachtplan,
            befehle::wetter,
            befehle::wissenstitel,
            befehle::wissenstitel_nachladen,
            befehle::wissen_suchen,
            befehle::artikel,
            befehle::artikel_liste,
            befehle::artikel_entfernen,
            befehle::artikel_verweis,
            befehle::artikel_bild,
            befehle::artikel_sammeln,
            befehle::im_finder,
            befehle::im_browser,
            menue::menue_stand,
        ])
        .on_menu_event(|app, ereignis| menue::gewaehlt(app, ereignis.id().as_ref()))
        .on_window_event(|fenster, ereignis| {
            if let WindowEvent::CloseRequested { api, .. } = ereignis {
                api.prevent_close();
                beenden(fenster.app_handle());
            }
        })
        .setup(|app| einrichten(app.handle()))
        .run(tauri::generate_context!())
        .expect("Die Sternenwarte startet nicht");
}

fn einrichten(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let pfade = app.path();
    let ablage = match std::env::var_os(DATEN).map(PathBuf::from) {
        Some(ordner) => Ablage::neu(ordner.join("daten"), ordner.join("speicher"))?,
        None => Ablage::neu(pfade.app_data_dir()?, pfade.app_cache_dir()?)?,
    };
    app.manage(ablage);
    app.manage(Werkstatt::default());
    app.manage(Wissen::default());
    menue::einrichten(app)?;
    WebviewWindowBuilder::new(app, FENSTER, WebviewUrl::default())
        .title("Sternenwarte")
        .inner_size(1440.0, 900.0)
        .min_inner_size(1080.0, 680.0)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        .traffic_light_position(LogicalPosition::new(16.0, 24.0))
        // Der Prüfstand klickt, ohne das Fenster nach vorn zu holen und den Nutzer zu stören.
        .accept_first_mouse(cfg!(feature = "pruefstand"))
        .build()?;
    #[cfg(feature = "pruefstand")]
    pruefstand::starten(app);
    Ok(())
}

/// Beendet die App. Läuft noch etwas, entscheidet der Nutzer.
pub fn beenden(app: &AppHandle) {
    let Some(folge) = app.state::<Werkstatt>().laeuft_noch() else { return app.exit(0) };
    let handle = app.clone();
    app.dialog()
        .message(folge)
        .title("Es läuft noch etwas")
        .buttons(MessageDialogButtons::OkCancelCustom("Abbrechen und beenden".into(), "Weiterlaufen lassen".into()))
        .show(move |ja| {
            if ja {
                handle.exit(0);
            }
        });
}
