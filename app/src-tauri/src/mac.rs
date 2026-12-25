//! Die wenigen Stellen, die macOS direkt ansprechen, weil die Fensterbibliothek dafür nichts anbietet.

use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSArray, NSFileManager, NSString, NSURL};
use std::path::Path;
#[cfg(feature = "pruefstand")]
use {objc2::MainThreadMarker, tauri::WebviewWindow};

fn url(pfad: &Path) -> objc2::rc::Retained<NSURL> {
    NSURL::fileURLWithPath(&NSString::from_str(&pfad.to_string_lossy()))
}

pub fn im_finder(pfad: &Path) {
    NSWorkspace::sharedWorkspace().activateFileViewerSelectingURLs(&NSArray::from_retained_slice(&[url(pfad)]));
}

pub fn im_browser(adresse: &str) {
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(adresse)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}

pub fn in_den_papierkorb(pfad: &Path) -> Result<(), String> {
    NSFileManager::defaultManager()
        .trashItemAtURL_resultingItemURL_error(&url(pfad), None)
        .map_err(|f| f.localizedDescription().to_string())
}

/// Die Nummer des Fensters im System, für ein Bild davon.
#[cfg(feature = "pruefstand")]
pub fn nummer(fenster: &WebviewWindow) -> Option<isize> {
    let zeiger = fenster.ns_window().ok()?.cast::<objc2_app_kit::NSWindow>();
    MainThreadMarker::new()?;
    // SAFETY: Der Zeiger gehört dem lebenden Fenster, und wir sind im Hauptfaden
    Some(unsafe { &*zeiger }.windowNumber())
}

/// Die linke Maustaste an dieser Stelle der Seite, so wie macOS sie meldet. Der Zeiger des Nutzers bleibt, wo er ist.
#[cfg(feature = "pruefstand")]
pub fn maus(fenster: &WebviewWindow, griff: crate::pruefstand::Griff, x: f64, y: f64) {
    use crate::pruefstand::Griff;
    use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType, NSWindow};
    use objc2_foundation::NSPoint;

    let Ok(zeiger) = fenster.ns_window() else { return };
    // SAFETY: Der Zeiger gehört dem lebenden Fenster, und der Prüfstand ruft im Hauptfaden
    let fenster = unsafe { &*zeiger.cast::<NSWindow>() };
    let Some(inhalt) = fenster.contentView() else { return };
    let art = match griff {
        Griff::Druecken => NSEventType::LeftMouseDown,
        Griff::Ziehen => NSEventType::LeftMouseDragged,
        Griff::Loslassen => NSEventType::LeftMouseUp,
    };
    let stelle = NSPoint::new(x, inhalt.frame().size.height - y);
    let ereignis = NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        art, stelle, NSEventModifierFlags::empty(), 0.0, fenster.windowNumber(), None, 0, 1, 1.0,
    );
    if let Some(ereignis) = ereignis {
        fenster.sendEvent(&ereignis);
    }
}
