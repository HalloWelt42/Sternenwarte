import { existsSync, readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { achsen, azimutVon, hoeheVon, winkel } from "../../../src/lib/projektion";
import type { Himmelslage } from "../../../src/vertrag/Himmelslage";
import { kernLaden } from "./kern";
import { blickachsen, blickrichtung, geglaettet, geraeteachsen, neigung, versatzNachKurs, versatzNachNorden } from "./lage";

const nahe = (a: number, b: number) => expect(Math.abs(winkel(a, b))).toBeLessThan(0.01);

describe("Blick aus den Sensoren", () => {
  it("schaut aufrecht gehalten nach vorn", () => {
    const b = blickrichtung(blickachsen({ alpha: 0, beta: 90, gamma: 0 }, 0));
    nahe(b.azimut, 0);
    nahe(b.hoehe, 0);
    nahe(b.rolle, 0);
  });
  it("hebt den Blick, wenn die Oberkante nach hinten kippt", () => {
    // alpha zählt gegen den Uhrzeigersinn: 270 heißt nach Osten gedreht
    const b = blickrichtung(blickachsen({ alpha: 270, beta: 130, gamma: 0 }, 0));
    nahe(b.azimut, 90);
    nahe(b.hoehe, 40);
    nahe(b.rolle, 0);
  });
  it("bleibt quer gehalten gerade, weil sich die Anzeige mitdreht", () => {
    // Linke Seite unten: Das Gerät steht auf seiner linken Kante, die Anzeige dreht um 90 Grad
    const quer = blickachsen({ alpha: 90, beta: 0, gamma: -90 }, 90);
    nahe(blickrichtung(quer).hoehe, 0);
    nahe(blickrichtung(quer).rolle, 0);
    expect(quer.oben[2]).toBeCloseTo(1);
  });
  it("trifft mit der Karte dieselben Achsen, auch schräg", () => {
    const a = blickachsen({ alpha: 200, beta: 115, gamma: 25 }, 0);
    const k = achsen(blickrichtung(a));
    for (const n of ["vorn", "rechts", "oben"] as const) for (const i of [0, 1, 2]) expect(k[n][i]).toBeCloseTo(a[n][i]!, 5);
  });
  it("glättet, ohne die Achsen zu verziehen", () => {
    const [a, b] = [blickachsen({ alpha: 10, beta: 100, gamma: 5 }, 0), blickachsen({ alpha: 14, beta: 104, gamma: 1 }, 0)];
    const g = geglaettet(a, b, 0.5);
    expect(Math.hypot(...g.oben)).toBeCloseTo(1);
    const links = blickrichtung(g);
    expect(links.hoehe).toBeGreaterThan(hoeheVon(a.vorn));
    expect(links.hoehe).toBeLessThan(hoeheVon(b.vorn));
    for (const i of [0, 1, 2]) expect(achsen(links).rechts[i]).toBeCloseTo(g.rechts[i]!, 5);
  });
});

describe("Norden", () => {
  it("findet ihn aus dem Kurs der Oberkante, solange das Gerät flach genug liegt", () => {
    const flach = { alpha: 40, beta: 20, gamma: 3 };
    const v = versatzNachKurs(flach, 100)!;
    nahe(azimutVon(geraeteachsen(flach)[1]) + v, 100);
    expect(versatzNachKurs({ alpha: 40, beta: 80, gamma: 0 }, 100)).toBeNull();
  });
  it("übernimmt ihn von einer ausgerichteten Meldung in jeder Haltung", () => {
    for (const beta of [0, 60, 90, 140]) nahe(versatzNachNorden({ alpha: 80, beta, gamma: 10 }, { alpha: 35, beta, gamma: 10 }), 45);
  });
});

it("misst die Neigung der Rückseite", () => {
  expect(neigung({ alpha: 77, beta: 0, gamma: 0 })).toBeCloseTo(0);
  expect(neigung({ alpha: 12, beta: 37.5, gamma: 0 })).toBeCloseTo(37.5);
});

const KERN = new URL("../../daten/kern.wasm", import.meta.url);
describe.skipIf(!existsSync(KERN))("Kern im Browser", () => {
  it("rechnet wie die App und meldet Fehler verständlich", async () => {
    const fragen = await kernLaden(readFileSync(KERN));
    // 25. Dezember 2026, 21 Uhr MEZ in Berlin
    const lage = fragen<Himmelslage>("himmelslage", { zeit: 1_798_228_800_000, ort: { breite: 52.52, laenge: 13.41 } });
    expect(lage.sonnenblick.hoehe).toBeLessThan(-18);
    expect(lage.phase.beleuchtet).toBeGreaterThan(0.9);
    expect(() => fragen("stapeln")).toThrow(/gibt es im Browser nicht/);
  });
});
