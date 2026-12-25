import { expect, it } from "vitest";
import { ausdehnung, beginn, deklination, groesse, mittagVor, rektaszension, richtung, standort, zahl } from "./format";

it("schreibt Zahlen und Größen deutsch", () => {
  expect(zahl(-0.001, 2)).toBe("0,00");
  expect([5_000, 12_345, 999_400, 999_600, 2_228_000_000].map(groesse)).toEqual(["5,00 KB", "12,3 KB", "999 KB", "1,00 MB", "2,23 GB"]);
  expect(ausdehnung(178)).toBe("3,0°");
});
it("schreibt Himmelskoordinaten ohne 60 Sekunden", () => {
  expect(rektaszension(10.6847)).toBe("00 h 42 m 44 s");
  expect(rektaszension(359.99999)).toBe("00 h 00 m 00 s");
  expect(deklination(41.2691)).toBe(`+41° 16' 09"`);
  expect(deklination(-0.99999)).toBe(`-01° 00' 00"`);
  expect(standort(-33.9, 18.4)).toBe("33,90° S, 18,40° O");
  expect([0, 44, 350, 337].map(richtung)).toEqual(["N", "NO", "N", "NW"]);
});
it("beginnt eine Nacht am Mittag davor", () => {
  const an = (t: string) => new Date(t).getTime();
  expect(mittagVor(an("2026-12-25T21:30"))).toBe(an("2026-12-25T12:00"));
  expect(mittagVor(an("2026-12-26T03:00"))).toBe(an("2026-12-25T12:00"));
  expect(beginn("2026-08-17 01:16")).toBe("17.08.2026, 01:16");
});
