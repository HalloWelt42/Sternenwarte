// Rechnet, wohin die Zeit beim Abspielen springt. Kennt weder Uhr noch Fenster.

export interface Tempo {
  kennung: string;
  name: string;
  /** Himmelszeit je Sekunde in Millisekunden; bei `tage` so viele Tage je Sekunde, immer zur selben Uhrzeit */
  je: number;
  tage: boolean;
}
const MINUTE = 60_000;
export const TEMPI: Tempo[] = [
  { kennung: "ruhig", name: "5 min je Sekunde", je: 5 * MINUTE, tage: false },
  { kennung: "nacht", name: "20 min je Sekunde", je: 20 * MINUTE, tage: false },
  { kennung: "schnell", name: "1 h je Sekunde", je: 60 * MINUTE, tage: false },
  { kennung: "tage", name: "5 Tage je Sekunde", je: 5, tage: true },
];
export const tempoZu = (kennung: string) => TEMPI.find((t) => t.kennung === kennung) ?? TEMPI[1]!;

/** Zeit nach `vergangen` Millisekunden Abspielen ab `start` */
export function abgespielt(start: number, vergangen: number, tempo: Tempo): number {
  if (!tempo.tage) return start + (vergangen / 1000) * tempo.je;
  // Ganze Tage über den Kalender, damit die Uhrzeit auch über die Zeitumstellung hinweg gleich bleibt
  const t = new Date(start);
  return t.setDate(t.getDate() + Math.floor((vergangen / 1000) * tempo.je));
}
