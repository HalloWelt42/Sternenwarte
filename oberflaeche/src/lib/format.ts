// Zahlen, Zeiten und Himmelskoordinaten in deutscher Schreibweise

const formate = new Map<string, Intl.NumberFormat>();

/** Zahl mit fester Zahl von Nachkommastellen */
export function zahl(wert: number, stellen = 0): string {
  const schluessel = String(stellen);
  let f = formate.get(schluessel);
  if (!f) {
    f = new Intl.NumberFormat("de-DE", { minimumFractionDigits: stellen, maximumFractionDigits: stellen });
    formate.set(schluessel, f);
  }
  // Aus -0 wird 0
  return f.format(Number(wert.toFixed(stellen)) + 0);
}

/** Immer drei Ziffern: 0,00 bis 9,99, dann 10,0 bis 99,9, dann 100 bis 999, darüber die nächste Einheit */
export function groesse(bytes: number): string {
  const einheiten = ["KB", "MB", "GB", "TB"];
  let wert = bytes / 1000;
  let i = 0;
  while (wert >= 999.5 && i < einheiten.length - 1) {
    wert /= 1000;
    i += 1;
  }
  const stellen = wert < 9.995 ? 2 : wert < 99.95 ? 1 : 0;
  return `${zahl(wert, stellen)} ${einheiten[i]}`;
}

const zwei = (n: number) => String(n).padStart(2, "0");
const WOCHENTAGE = ["So", "Mo", "Di", "Mi", "Do", "Fr", "Sa"];

export const uhrzeit = (zeit: number) => {
  // Auf die nächste Minute, wie es eine Uhr anzeigt, die gerundet wird
  const d = new Date(Math.round(zeit / 60_000) * 60_000);
  return `${zwei(d.getHours())}:${zwei(d.getMinutes())}`;
};
export const tag = (zeit: number) => {
  const d = new Date(zeit);
  return `${zwei(d.getDate())}.${zwei(d.getMonth() + 1)}.`;
};
export const datum = (zeit: number) => `${tag(zeit)}${new Date(zeit).getFullYear()}`;
export const wochentag = (zeit: number) => WOCHENTAGE[new Date(zeit).getDay()];

/** "2026-08-17 01:16" wird "17.08.2026, 01:16" */
export function beginn(text: string, mitZeit = true): string {
  const t = /^(\d{4})-(\d\d)-(\d\d)(?:[ T](\d\d:\d\d))?/.exec(text);
  if (!t) return text;
  return `${t[3]}.${t[2]}.${t[1]}${mitZeit && t[4] ? `, ${t[4]}` : ""}`;
}

/** Der Mittag vor diesem Zeitpunkt; mit ihm fängt jede Nacht an. */
export function mittagVor(zeit: number): number {
  const d = new Date(zeit);
  if (d.getHours() < 12) d.setDate(d.getDate() - 1);
  return d.setHours(12, 0, 0, 0);
}

/** "00 h 42 m 44 s" */
export function rektaszension(grad: number): string {
  const s = Math.round((((grad % 360) + 360) % 360) * 240) % 86_400;
  return `${zwei(Math.floor(s / 3600))} h ${zwei(Math.floor(s / 60) % 60)} m ${zwei(s % 60)} s`;
}

/** +41° 16' 09" */
export function deklination(grad: number): string {
  const s = Math.round(Math.abs(grad) * 3600);
  return `${grad < 0 ? "-" : "+"}${zwei(Math.floor(s / 3600))}° ${zwei(Math.floor(s / 60) % 60)}' ${zwei(s % 60)}"`;
}

const RICHTUNGEN = ["N", "NO", "O", "SO", "S", "SW", "W", "NW"];
export const richtung = (azimut: number) => RICHTUNGEN[((Math.round(azimut / 45) % 8) + 8) % 8]!;

export const standort = (breite: number, laenge: number) =>
  `${zahl(Math.abs(breite), 2)}° ${breite < 0 ? "S" : "N"}, ${zahl(Math.abs(laenge), 2)}° ${laenge < 0 ? "W" : "O"}`;

/** Bogenminuten, große Ausdehnungen in Grad */
export const ausdehnung = (minuten: number) =>
  minuten >= 120 ? `${zahl(minuten / 60, 1)}°` : `${zahl(minuten, minuten < 10 ? 1 : 0)}'`;

export const dauer = (sekunden: number) =>
  sekunden < 60 ? `${zahl(sekunden, 1)} s` : `${Math.floor(sekunden / 60)} min ${zwei(Math.floor(sekunden % 60))} s`;
