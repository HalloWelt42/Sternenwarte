// Wolken am Standort, wie in der Mac-App (app/src-tauri/src/netz.rs). Den Ort bekommt der Dienst nur auf einen Kilometer genau.
import type { Ort } from "../../../src/vertrag/Ort";
import type { Wetter } from "../../../src/vertrag/Wetter";

const DIENST = "https://api.brightsky.dev";
const TAG = 86_400_000;
const FRIST = 15_000;

async function holen<T>(weg: string): Promise<T> {
  const antwort = await fetch(`${DIENST}/${weg}`, { signal: AbortSignal.timeout(FRIST) });
  if (!antwort.ok) throw new Error(`Antwort ${antwort.status}`);
  return (await antwort.json()) as T;
}
type Werte = { cloud_cover: number | null; temperature: number | null };

export async function wetter({ breite, laenge }: Ort): Promise<Wetter> {
  const ort = `lat=${breite.toFixed(2)}&lon=${laenge.toFixed(2)}`;
  const geholt = Date.now();
  const anfang = (Math.floor(geholt / TAG) - 1) * TAG;
  const tag = (zeit: number) => `${new Date(zeit).toISOString().slice(0, 10)}T00:00Z`;
  const [jetzt, verlauf] = await Promise.all([
    holen<{ weather: Werte }>(`current_weather?${ort}`),
    // Ohne Vorhersage bleibt immer noch das Wetter von jetzt
    holen<{ weather: Werte[] }>(`weather?${ort}&date=${tag(anfang)}&last_date=${tag(anfang + 5 * TAG)}`).catch(() => ({ weather: [] })),
  ]);
  const stunden = verlauf.weather.flatMap((w, i): [number, number][] => (w.cloud_cover === null ? [] : [[anfang + (i * TAG) / 24, w.cloud_cover]]));
  return { wolken: jetzt.weather.cloud_cover, temperatur: jetzt.weather.temperature, stunden, geholt };
}
