// Der Rechenkern der App als WebAssembly (browser/src/lib.rs). Frage und Antwort gehen als JSON durch seinen Speicher.

interface Ausfuhr extends WebAssembly.Exports {
  memory: WebAssembly.Memory;
  platz(laenge: number): number;
  frei(stelle: number, laenge: number): void;
  fragen(stelle: number, laenge: number): bigint;
}

export async function kernLaden(bytes: BufferSource): Promise<<T>(befehl: string, werte?: object) => T> {
  const { instance } = await WebAssembly.instantiate(bytes);
  const kern = instance.exports as Ausfuhr;
  return <T>(befehl: string, werte: object = {}) => {
    const frage = new TextEncoder().encode(JSON.stringify({ befehl, werte }));
    const hin = kern.platz(frage.length);
    new Uint8Array(kern.memory.buffer, hin, frage.length).set(frage);
    const zurueck = BigInt.asUintN(64, kern.fragen(hin, frage.length));
    const [stelle, laenge] = [Number(zurueck >> 32n), Number(zurueck & 0xffff_ffffn)];
    const text = new TextDecoder().decode(new Uint8Array(kern.memory.buffer, stelle, laenge));
    kern.frei(stelle, laenge);
    const antwort = JSON.parse(text) as { gut: T } | { fehler: string };
    if ("fehler" in antwort) throw new Error(antwort.fehler);
    return antwort.gut;
  };
}
