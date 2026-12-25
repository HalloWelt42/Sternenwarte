import { expect, test } from "vitest";
import { abgespielt, tempoZu } from "./zeitraffer";

const ABEND = new Date(2026, 2, 27, 22, 30).getTime();

test("eine Nacht läuft gleichmäßig", () => {
  expect(abgespielt(ABEND, 3000, tempoZu("nacht")) - ABEND).toBe(3_600_000);
});
test("Tage behalten die Uhrzeit, auch über die Zeitumstellung", () => {
  // Am 29. März 2026 beginnt die Sommerzeit
  const t = new Date(abgespielt(ABEND, 1000, tempoZu("tage")));
  expect([t.getDate(), t.getMonth(), t.getHours(), t.getMinutes()]).toEqual([1, 3, 22, 30]);
});
test("ein unbekanntes Tempo ist das übliche", () => expect(tempoZu("?").kennung).toBe("nacht"));
