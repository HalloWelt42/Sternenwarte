import { expect, it } from "vitest";
import { kugel, RUHELAGE } from "./kugel";
import { blickvektor } from "./projektion";

it("zeigt in Ruhe Norden hinten, Osten rechts und den Zenit oben", () => {
  const { hin } = kugel(RUHELAGE, 100, 100);
  expect(hin(blickvektor(0, 0))).toMatchObject({ vorn: false });
  expect(hin(blickvektor(0, 180))).toMatchObject({ vorn: true });
  expect(hin(blickvektor(0, 90)).x).toBeGreaterThan(80);
  expect(hin(blickvektor(90, 0)).y).toBeLessThan(20);
});
it("dreht alles gemeinsam", () => {
  const { hin } = kugel({ drehen: 180, neigen: 24 }, 100, 100);
  expect(hin(blickvektor(0, 0)).vorn).toBe(true);
  expect(hin(blickvektor(0, 90)).x).toBeLessThan(20);
});
