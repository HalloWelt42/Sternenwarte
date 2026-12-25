import { melden } from "./meldungen.svelte";

/**
 * Für alles, was beim Ziehen eines Reglers ständig neu gefragt wird: Es läuft höchstens eine Anfrage, und danach zählt
 * nur die neueste. So überholt keine alte Antwort eine neue.
 */
export function neueste<A extends unknown[]>(tun: (...werte: A) => Promise<void>): (...werte: A) => void {
  let laeuft = false;
  let naechste: A | null = null;
  return async (...werte) => {
    naechste = werte;
    if (laeuft) return;
    laeuft = true;
    while (naechste) {
      const dran: A = naechste;
      naechste = null;
      await tun(...dran).catch((grund: unknown) => melden(String(grund)));
    }
    laeuft = false;
  };
}
