//! Die Menüleiste. Die Hülle kennt nur Namen und Kürzel; was ein Punkt tut und ob er gerade geht, weiß die Oberfläche
//! (oberflaeche/src/lib/tun.svelte.ts). Sie bekommt die Kennung als Ereignis `menue`.

use std::collections::HashMap;
use std::sync::Mutex;
use tauri::menu::{AboutMetadataBuilder, CheckMenuItemBuilder, Menu, MenuItemBuilder, MenuItemKind, SubmenuBuilder};
use tauri::{AppHandle, Emitter, Manager, Wry};

/// Beenden wirkt auch, wenn die Oberfläche nicht antwortet.
const BEENDEN: &str = "beenden";

enum Teil {
    Punkt(&'static str, &'static str, Option<&'static str>),
    Haken(&'static str, &'static str),
    Tastenhaken(&'static str, &'static str, &'static str),
    Strich,
}
use Teil::{Haken, Punkt, Strich, Tastenhaken};

const ABLAGE: &[Teil] = &[
    Punkt("arbeitsordner", "Arbeitsordner wählen ...", Some("Cmd+O")),
    Punkt("importieren", "Vom Teleskop importieren ...", Some("Cmd+I")),
    Punkt("neu_lesen", "Neu einlesen", Some("Cmd+R")),
    Strich,
    Punkt("exportieren", "Bild exportieren ...", Some("Cmd+E")),
    Punkt("im_finder", "Im Finder zeigen", None),
];

const BILD: &[Teil] = &[
    Punkt("stapeln", "Stapeln", Some("Cmd+B")),
    Haken("vergleichen", "Vergleichen"),
    Punkt("vorher_merken", "Als Vorher merken", None),
    Strich,
    Punkt("drehen_links", "Nach links drehen", Some("Cmd+L")),
    Punkt("drehen_rechts", "Nach rechts drehen", Some("Shift+Cmd+R")),
    Haken("spiegeln", "Spiegeln"),
    Punkt("ausrichtung_zurueck", "Ausrichtung zurücksetzen", None),
    Strich,
    Haken("ueberbelichtung", "Überbelichtung zeigen"),
    Punkt("entwicklung_zurueck", "Entwicklung zurücksetzen", None),
];

const HIMMEL: &[Teil] = &[
    Haken("jetzt", "Jetzt"),
    Haken("abspielen", "Zeitraffer"),
    Punkt("zentrieren", "Auf das Ziel richten", None),
    Strich,
    Haken("karte_kuppel", "Kuppel"),
    Haken("karte_panorama", "Panorama"),
    Haken("karte_himmel", "Himmel 3D"),
    Strich,
    Haken("sterne", "Sterne"),
    Haken("sternbilder", "Sternbilder"),
    Haken("gitter", "Gitter"),
    Haken("aufnahmen", "Eigene Aufnahmen"),
];

const DARSTELLUNG: &[Teil] = &[
    Tastenhaken("dunkelkammer", "Dunkelkammer", "Cmd+1"),
    Tastenhaken("sternkompass", "Sternkompass", "Cmd+2"),
    Tastenhaken("wissen", "Wissen", "Cmd+3"),
    Tastenhaken("draussen", "Draußen", "Cmd+4"),
    Strich,
    Haken("thema_dunkel", "Dunkel"),
    Haken("thema_hell", "Hell"),
    Haken("thema_system", "Wie das System"),
    Tastenhaken("rotlicht", "Rotlicht", "Shift+Cmd+D"),
    Strich,
    Punkt("schrift_groesser", "Schrift größer", Some("Alt+Cmd+Plus")),
    Punkt("schrift_kleiner", "Schrift kleiner", Some("Alt+Cmd+-")),
    Strich,
    Punkt("zoom_rein", "Größer", Some("Cmd+Plus")),
    Punkt("zoom_raus", "Kleiner", Some("Cmd+-")),
    Punkt("zoom_alles", "Einpassen", Some("Cmd+0")),
    Strich,
    Haken("seitenleiste", "Seitenleiste"),
    Tastenhaken("vollbild", "Vollbild", "Ctrl+Cmd+F"),
];

/// Die gebauten Punkte nach ihrer Kennung.
#[derive(Default)]
pub struct Leiste(Mutex<HashMap<String, MenuItemKind<Wry>>>);

type Bau<'a> = SubmenuBuilder<'a, Wry, AppHandle>;

fn anfuegen<'a>(
    app: &AppHandle,
    punkte: &mut HashMap<String, MenuItemKind<Wry>>,
    mut menue: Bau<'a>,
    teile: &[Teil],
) -> tauri::Result<Bau<'a>> {
    for teil in teile {
        let (id, punkt) = match teil {
            Strich => {
                menue = menue.separator();
                continue;
            }
            Punkt(id, text, kuerzel) => {
                let mut punkt = MenuItemBuilder::with_id(*id, text.replace('&', "&&"));
                if let Some(kuerzel) = kuerzel {
                    punkt = punkt.accelerator(kuerzel);
                }
                (*id, MenuItemKind::MenuItem(punkt.build(app)?))
            }
            Tastenhaken(id, text, kuerzel) => {
                (*id, MenuItemKind::Check(CheckMenuItemBuilder::with_id(*id, *text).accelerator(kuerzel).build(app)?))
            }
            Haken(id, text) => (*id, MenuItemKind::Check(CheckMenuItemBuilder::with_id(*id, *text).build(app)?)),
        };
        menue = match &punkt {
            MenuItemKind::Check(p) => menue.item(p),
            MenuItemKind::MenuItem(p) => menue.item(p),
            _ => menue,
        };
        punkte.insert(id.to_owned(), punkt);
    }
    Ok(menue)
}

pub fn einrichten(app: &AppHandle) -> tauri::Result<()> {
    let mut punkte = HashMap::new();
    let mut fuellen = |menue, teile: &[Teil]| anfuegen(app, &mut punkte, menue, teile);
    let ueber = AboutMetadataBuilder::new()
        .version(Some(app.package_info().version.to_string()))
        .copyright(Some("© 2026 HalloWelt42"))
        .build();
    let programm =
        SubmenuBuilder::new(app, "Sternenwarte").about_with_text("Über Sternenwarte", Some(ueber)).separator();
    let programm = fuellen(programm, &[Punkt("einstellungen", "Einstellungen ...", Some("Cmd+,")), Strich])?
        .hide_with_text("Sternenwarte ausblenden")
        .hide_others_with_text("Andere ausblenden")
        .show_all_with_text("Alle einblenden")
        .separator();
    let programm = fuellen(programm, &[Punkt(BEENDEN, "Sternenwarte beenden", Some("Cmd+Q"))])?.build()?;
    let ablage = fuellen(SubmenuBuilder::new(app, "Ablage"), ABLAGE)?
        .separator()
        .close_window_with_text("Fenster schließen")
        .build()?;
    let bearbeiten = SubmenuBuilder::new(app, "Bearbeiten")
        .undo_with_text("Widerrufen")
        .redo_with_text("Wiederholen")
        .separator()
        .cut_with_text("Ausschneiden")
        .copy_with_text("Kopieren")
        .paste_with_text("Einsetzen")
        .select_all_with_text("Alles auswählen")
        .build()?;
    let bild = fuellen(SubmenuBuilder::new(app, "Bild"), BILD)?.build()?;
    let himmel = fuellen(SubmenuBuilder::new(app, "Himmel"), HIMMEL)?.build()?;
    let darstellung = fuellen(SubmenuBuilder::new(app, "Darstellung"), DARSTELLUNG)?.build()?;
    let fenster = SubmenuBuilder::new(app, "Fenster")
        .minimize_with_text("Im Dock ablegen")
        .maximize_with_text("Zoomen")
        .build()?;
    let hilfe =
        fuellen(SubmenuBuilder::new(app, "Hilfe"), &[Punkt("hilfe", "Sternenwarte Hilfe", Some("Cmd+Shift+/"))])?
            .build()?;
    let leiste =
        Menu::with_items(app, &[&programm, &ablage, &bearbeiten, &bild, &himmel, &darstellung, &fenster, &hilfe])?;
    app.set_menu(leiste)?;
    fenster.set_as_windows_menu_for_nsapp()?;
    hilfe.set_as_help_menu_for_nsapp()?;
    app.manage(Leiste(Mutex::new(punkte)));
    Ok(())
}

pub fn gewaehlt(app: &AppHandle, kennung: &str) {
    if kennung == BEENDEN {
        crate::beenden(app);
    } else {
        let _ = app.emit("menue", kennung);
    }
}

/// Sperrt, was gerade nicht geht, und setzt die Haken.
#[tauri::command]
pub fn menue_stand(app: AppHandle, gesperrt: Vec<String>, haken: Vec<String>) -> Result<(), String> {
    let leiste = app.state::<Leiste>();
    let punkte = leiste.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    for (kennung, punkt) in punkte.iter() {
        let frei = !gesperrt.contains(kennung);
        let gesetzt = match punkt {
            MenuItemKind::MenuItem(p) => p.set_enabled(frei),
            MenuItemKind::Check(p) => p.set_enabled(frei).and_then(|()| p.set_checked(haken.contains(kennung))),
            _ => Ok(()),
        };
        gesetzt.map_err(|f| f.to_string())?;
    }
    Ok(())
}
