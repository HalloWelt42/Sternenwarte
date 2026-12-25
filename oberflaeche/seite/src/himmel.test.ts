import { expect, test } from "vitest";
import { winkel } from "../../src/lib/projektion";
import { lageZu, type Himmelsdaten } from "./himmel";

const lage = (sternzeit: number, ra: number, beleuchtet: number) => ({
  sternzeit, sonne: { ra: 300, dec: -21 }, sonnenblick: { hoehe: 0, azimut: 0 }, mond: { ra, dec: 4 },
  mondblick: { hoehe: 0, azimut: 0 }, phase: { beleuchtet, zunehmend: true, name: "" },
});
const h: Himmelsdaten = {
  ort: { breite: 52.52, laenge: 13.41 }, beginn: 0, schritt: 3_600_000, sternnamen: [], sternbilder: [], objekte: [],
  lagen: [lage(350, 359.8, 0.2), lage(5.04, 0.4, 0.3)],
};

test("zwischen zwei Stunden, auch über die Null hinweg", () => {
  const l = lageZu(h, 1_800_000);
  expect(Math.abs(winkel(l.mond.ra, 0.1))).toBeLessThan(1e-9);
  expect(Math.abs(winkel(l.sternzeit, 357.52))).toBeLessThan(0.01);
  expect(l.phase.beleuchtet).toBeCloseTo(0.25);
});
test("am Ende der Daten gilt die letzte Lage", () => {
  expect(Math.abs(winkel(lageZu(h, 3_600_000).mond.ra, 0.4))).toBeLessThan(1e-9);
});
