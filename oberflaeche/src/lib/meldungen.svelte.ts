// Was der Nutzer erfahren soll, ohne dass es ihn aufhält. Meldungen verschwinden von selbst oder per Klick.

const DAUER = 12_000;
let nummer = 0;

export type Art = "stoerung" | "fertig";
export const meldungen = $state<{ id: number; text: string; art: Art; pfad?: string }[]>([]);

/** Mit `pfad` lässt sich die Datei gleich im Finder zeigen. */
export function melden(text: string, art: Art = "stoerung", pfad?: string): void {
  if (meldungen.some((m) => m.text === text)) return;
  const id = ++nummer;
  meldungen.push({ id, text, art, pfad });
  setTimeout(() => schliessen(id), DAUER);
}

export function schliessen(id: number): void {
  const platz = meldungen.findIndex((m) => m.id === id);
  if (platz >= 0) meldungen.splice(platz, 1);
}
