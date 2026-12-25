import { describe, expect, it } from "vitest";
import { ANSICHTEN, azimutVon, blickvektor, drehung, geschoben, gezoomt, hoeheVon, projektion, richtungsvektor } from "./projektion";
import type { Kartenart } from "../vertrag/Kartenart";

const [B, H] = [900, 700];
const ORT = { breite: 52.52, laenge: 13.41 };

describe("Himmel über dem Standort", () => {
  it("steht der Himmelspol im Norden, so hoch wie die geografische Breite", () => {
    const v = drehung(123, ORT)(richtungsvektor(40, 90));
    expect(hoeheVon(v)).toBeCloseTo(52.52, 6);
    expect(Math.min(azimutVon(v), 360 - azimutVon(v))).toBeCloseTo(0, 6);
  });
  it("steht im Süden am höchsten, was gerade durch den Meridian geht, und geht danach nach Westen", () => {
    const v = drehung(100, ORT)(richtungsvektor(100, 10));
    expect(hoeheVon(v)).toBeCloseTo(90 - 52.52 + 10, 6);
    expect(azimutVon(v)).toBeCloseTo(180, 6);
    expect(azimutVon(drehung(130, ORT)(richtungsvektor(100, 10)))).toBeGreaterThan(200);
  });
});

describe("Karte", () => {
  it("zeigt in der Kuppel Norden oben und Osten links", () => {
    const p = projektion("kuppel", ANSICHTEN.kuppel, B, H);
    expect(p.hin(blickvektor(10, 0))!.y).toBeLessThan(H / 2);
    expect(p.hin(blickvektor(10, 90))!.x).toBeLessThan(B / 2);
    expect(p.hin(blickvektor(-5, 90))).toBeNull();
  });
  it("zeigt nach Süden geblickt Westen rechts und Höheres weiter oben", () => {
    for (const art of ["panorama", "himmel"] as const) {
      const p = projektion(art, ANSICHTEN[art], B, H);
      expect(p.hin(blickvektor(30, 210))!.x).toBeGreaterThan(B / 2);
      expect(p.hin(blickvektor(50, 180))!.y).toBeLessThan(p.hin(blickvektor(20, 180))!.y);
    }
  });
  it("findet vom Schirm zurück an dieselbe Stelle", () => {
    for (const art of Object.keys(ANSICHTEN) as Kartenart[]) {
      const p = projektion(art, ANSICHTEN[art], B, H);
      for (const [hoehe, azimut] of [[35, 170], [60, 200], [12, 150]] as const) {
        const v = p.zurueck(p.hin(blickvektor(hoehe, azimut))!)!;
        expect(hoeheVon(v)).toBeCloseTo(hoehe, 5);
        expect(azimutVon(v)).toBeCloseTo(azimut, 5);
      }
    }
  });
  it("hält beim Vergrößern die Stelle unter dem Zeiger fest", () => {
    const zeiger = { x: 560, y: 300 };
    for (const art of Object.keys(ANSICHTEN) as Kartenart[]) {
      const v = projektion(art, ANSICHTEN[art], B, H).zurueck(zeiger)!;
      const neu = gezoomt(art, ANSICHTEN[art], 2, zeiger, B, H);
      const p = projektion(art, neu, B, H).hin(v)!;
      expect(Math.hypot(p.x - zeiger.x, p.y - zeiger.y)).toBeLessThan(1);
    }
  });
  it("folgt beim Ziehen dem Zeiger", () => {
    const neu = geschoben("himmel", ANSICHTEN.himmel, 100, 0, B, H);
    expect(neu.azimut).toBeLessThan(180);
    expect(geschoben("kuppel", ANSICHTEN.kuppel, 5000, 0, B, H).x).toBeLessThan(B);
  });
});
