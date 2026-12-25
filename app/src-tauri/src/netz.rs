//! Zugriffe aufs Netz: Wikipedia und Wetter. Mitgeschickt wird nur, was die Anfrage braucht.

use crate::vertrag::Wetter;
use serde::Deserialize;
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sternenwarte_kern::himmel::Ort;
use sternenwarte_kern::wiki::quelle::FEHLT;
use sternenwarte_kern::Steuerung;
use ureq::Agent;

const KENNUNG: &str = concat!("Sternenwarte/", env!("CARGO_PKG_VERSION"));
const FRIST: Duration = Duration::from_secs(60);
/// Bilder der Wikipedia sind manchmal riesig
const HOECHSTENS: u64 = 150 * 1024 * 1024;
/// So viele Sekunden wartet eine Abfrage höchstens, wenn ein Dienst drosselt
const GEDULD: u64 = 20;
/// So lange gilt eine Wettermeldung
const WETTER_FRIST: Duration = Duration::from_secs(20 * 60);

pub fn jetzt() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// Wie lange ein gedrosselter Dienst warten lässt; `None`, wenn das niemand abwarten will
fn wartezeit(angabe: Option<&str>) -> Option<Duration> {
    let sekunden: u64 = angabe?.trim().parse().ok()?;
    (sekunden <= GEDULD).then(|| Duration::from_secs(sekunden + 1))
}

/// Wartet und merkt dabei, wenn abgebrochen wird.
pub fn pausieren(bis: Instant, steuerung: &Steuerung) -> Result<(), String> {
    while Instant::now() < bis {
        steuerung.pruefen().map_err(|e| e.to_string())?;
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

pub fn laden(adresse: &str) -> Result<Vec<u8>, String> {
    laden_mit(adresse, &Steuerung::still())
}

/// Wie `laden`, aber eine erzwungene Wartezeit lässt sich abbrechen.
pub fn laden_mit(adresse: &str, steuerung: &Steuerung) -> Result<Vec<u8>, String> {
    static AGENT: OnceLock<Agent> = OnceLock::new();
    let agent = AGENT.get_or_init(|| {
        Agent::config_builder()
            .timeout_global(Some(FRIST))
            .timeout_connect(Some(Duration::from_secs(10)))
            // Auch eine Absage lesen: Bei einer Drosselung steht darin, wie lange zu warten ist
            .http_status_as_error(false)
            .build()
            .into()
    });
    let fragen = || {
        agent.get(adresse).header("User-Agent", KENNUNG).call().map_err(|f| match f {
            ureq::Error::Timeout(_) => "keine Antwort".to_string(),
            _ => "keine Verbindung".to_string(),
        })
    };
    let mut antwort = fragen()?;
    if antwort.status() == 429 {
        let kopf = antwort.headers().get("retry-after").and_then(|w| w.to_str().ok());
        if let Some(pause) = wartezeit(kopf) {
            pausieren(Instant::now() + pause, steuerung)?;
            antwort = fragen()?;
        }
    }
    match antwort.status().as_u16() {
        200..=299 => {}
        404 => return Err(FEHLT.to_string()),
        429 => return Err("zu viele Anfragen, bitte später noch einmal".to_string()),
        n => return Err(format!("Antwort {n}")),
    }
    antwort.body_mut().with_config().limit(HOECHSTENS).read_to_vec().map_err(|_| "Verbindung abgerissen".to_string())
}

#[derive(Deserialize)]
struct Meldung {
    weather: Werte,
}
#[derive(Deserialize)]
struct Werte {
    cloud_cover: Option<f64>,
    temperature: Option<f64>,
}

#[derive(Deserialize)]
struct Verlauf {
    weather: Vec<Stunde>,
}
#[derive(Deserialize)]
struct Stunde {
    cloud_cover: Option<f64>,
}

const TAG: f64 = 86_400_000.0;

fn verstehen<T: serde::de::DeserializeOwned>(roh: &[u8]) -> Result<T, String> {
    serde_json::from_slice(roh).map_err(|_| "Antwort nicht verständlich".to_string())
}

/// Bedeckung von gestern bis in drei Tagen. Der Dienst antwortet lückenlos je Stunde ab dem Anfang des ersten Tages (UTC).
fn vorhersage(ort: Ort, zeit: f64) -> Result<Vec<(f64, f64)>, String> {
    let anfang = ((zeit / TAG).floor() - 1.0) * TAG;
    let adresse = format!(
        "https://api.brightsky.dev/weather?lat={:.2}&lon={:.2}&date={}T00:00Z&last_date={}T00:00Z",
        ort.breite,
        ort.laenge,
        datum(anfang),
        datum(anfang + 5.0 * TAG)
    );
    let verlauf: Verlauf = verstehen(&laden(&adresse)?)?;
    let stunden = verlauf.weather.iter().enumerate();
    Ok(stunden.filter_map(|(i, s)| Some((anfang + i as f64 * TAG / 24.0, s.cloud_cover?))).collect())
}

/// Kalendertag (UTC) als JJJJ-MM-TT, nach dem Verfahren von Howard Hinnant
fn datum(zeit: f64) -> String {
    let z = (zeit / TAG).floor() as i64 + 719_468;
    let aera = z.div_euclid(146_097);
    let t = z.rem_euclid(146_097);
    let jahr = (t - t / 1460 + t / 36_524 - t / 146_096) / 365;
    let im_jahr = t - (365 * jahr + jahr / 4 - jahr / 100);
    let m = (5 * im_jahr + 2) / 153;
    let monat = if m < 10 { m + 3 } else { m - 9 };
    let jahr = jahr + aera * 400 + i64::from(monat <= 2);
    format!("{jahr:04}-{monat:02}-{:02}", im_jahr - (153 * m + 2) / 5 + 1)
}

/// Wetter am Standort, höchstens alle 20 Minuten neu. Den Ort bekommt der Wetterdienst nur auf einen Kilometer genau.
pub fn wetter(ort: Ort) -> Result<Wetter, String> {
    static LETZTES: Mutex<Option<(Instant, String, Wetter)>> = Mutex::new(None);
    let adresse = format!("https://api.brightsky.dev/current_weather?lat={:.2}&lon={:.2}", ort.breite, ort.laenge);
    let mut letztes = LETZTES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some((wann, wo, wetter)) = letztes.as_ref() {
        if wann.elapsed() < WETTER_FRIST && *wo == adresse {
            return Ok(wetter.clone());
        }
    }
    let meldung: Meldung = verstehen(&laden(&adresse)?)?;
    let geholt = jetzt();
    let wetter = Wetter {
        wolken: meldung.weather.cloud_cover,
        temperatur: meldung.weather.temperature,
        // Ohne Vorhersage bleibt immer noch das Wetter von jetzt
        stunden: vorhersage(ort, geholt).unwrap_or_default(),
        geholt,
    };
    *letztes = Some((Instant::now(), adresse, wetter.clone()));
    Ok(wetter)
}

#[cfg(test)]
mod pruefung {
    use super::*;

    #[test]
    fn kalendertage() {
        assert_eq!(datum(0.0), "1970-01-01");
        assert_eq!(datum(1_798_196_400_000.0), "2026-12-25");
        assert_eq!(datum(1_709_164_800_000.0), "2024-02-29");
        assert_eq!(datum(1_798_761_600_000.0), "2027-01-01");
    }

    #[test]
    fn abbrechen_beendet_die_wartezeit() {
        let halt = std::sync::atomic::AtomicBool::new(true);
        let beginn = Instant::now();
        assert!(pausieren(beginn + Duration::from_secs(20), &Steuerung::neu(&halt, |_, _| {})).is_err());
        assert!(beginn.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn wartet_nur_kurz() {
        assert_eq!(wartezeit(Some("11")), Some(Duration::from_secs(12)));
        assert_eq!(wartezeit(Some("600")), None);
        assert_eq!(wartezeit(Some("Fri, 25 Dec 2026")), None);
        assert_eq!(wartezeit(None), None);
    }
}
