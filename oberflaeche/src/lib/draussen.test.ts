import { expect, test } from "vitest";
import type { Nacht } from "../vertrag/Nacht";
import { verlauf } from "./draussen";

const nacht = (ziel: number[]) => ({ von: 1000, schritt: 100, ziel }) as unknown as Nacht;

test("ein aufsteigendes Ziel wird erst noch hoch genug", () => {
  expect(verlauf(nacht([0, 20, 40, 60]), 1050)).toEqual({ steigt: true, hoch: false, wechsel: 1125 });
});
test("ein sinkendes bleibt es nur eine Weile", () => {
  expect(verlauf(nacht([60, 40, 20, 0]), 1000)).toEqual({ steigt: false, hoch: true, wechsel: 1175 });
});
test("ein hohes Ziel bleibt hoch", () => expect(verlauf(nacht([50, 60, 50]), 1000).wechsel).toBeNull());
test("nach dem Ende der Kurve geht nichts schief", () => expect(verlauf(nacht([50, 60, 50]), 99_999).hoch).toBe(true));
