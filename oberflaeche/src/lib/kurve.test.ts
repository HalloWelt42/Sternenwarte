import { expect, it } from "vitest";
import { eingefuegt, kurve, verschoben, type Punkt } from "./kurve";

const P: Punkt[] = [[0, 0], [0.15, 0.18], [0.5, 0.6], [0.85, 0.93], [1, 1]];

it("geht durch ihre Punkte und fällt nie", () => {
  const f = kurve(P);
  for (const [x, y] of P) expect(f(x)).toBeCloseTo(y, 9);
  for (let i = 1; i <= 200; i += 1) expect(f(i / 200)).toBeGreaterThanOrEqual(f((i - 1) / 200) - 1e-9);
});
it("lässt Punkte ihre Nachbarn nicht überholen", () => {
  expect(verschoben(P, 1, 0.9, 0.5)[1]![0]).toBeCloseTo(0.49);
  expect(verschoben(P, 0, 0.4, 0.1)[0]).toEqual([0, 0.1]);
  expect(eingefuegt(P, 0.3, 0.4)).toMatchObject({ stelle: 2 });
  expect(eingefuegt(P, 0.501, 0.4)).toBeNull();
});
