// Aus den Bewegungssensoren wird ein Blick an den Himmel. Gerechnet wird wie in der Karte mit Richtungen [Osten, Norden, oben].
import { azimutVon, blickvektor, hoeheVon, klemmen, mal, winkel, type Achsen, type Ansicht, type Vektor } from "../../../src/lib/projektion";

const GRAD = Math.PI / 180;

/** Drehung des Geräts, wie sie der Browser meldet: alpha um die Hochachse, beta nach vorn, gamma zur Seite */
export interface Drehung {
  alpha: number;
  beta: number;
  gamma: number;
}
/** Die Achsen des Geräts im Raum: x nach rechts, y zur Oberkante, z aus dem Schirm heraus */
export function geraeteachsen({ alpha, beta, gamma }: Drehung): [Vektor, Vektor, Vektor] {
  const [ca, sa] = [Math.cos(alpha * GRAD), Math.sin(alpha * GRAD)];
  const [cb, sb] = [Math.cos(beta * GRAD), Math.sin(beta * GRAD)];
  const [cg, sg] = [Math.cos(gamma * GRAD), Math.sin(gamma * GRAD)];
  return [
    [ca * cg - sa * sb * sg, sa * cg + ca * sb * sg, -cb * sg],
    [-sa * cb, ca * cb, sb],
    [ca * sg + sa * sb * cg, sa * sg - ca * sb * cg, cb * cg],
  ];
}

const summe = (a: Vektor, f: number, b: Vektor, g: number) => [0, 1, 2].map((i) => a[i]! * f + b[i]! * g) as Vektor;
const eins = (v: Vektor) => {
  const l = Math.hypot(...v) || 1;
  return v.map((w) => w / l) as Vektor;
};

/** Der Blick geht durch den Schirm hindurch. `schirm` ist die Drehung der Anzeige gegen das Gerät in Grad. */
export function blickachsen(d: Drehung, schirm: number): Achsen {
  const [x, y, z] = geraeteachsen(d);
  const [c, s] = [Math.cos(schirm * GRAD), Math.sin(schirm * GRAD)];
  return { vorn: z.map((w) => -w) as Vektor, rechts: summe(x, c, y, -s), oben: summe(x, s, y, c) };
}

/** Nimmt das Zittern heraus: `anteil` sagt, wie weit der neue Wert den alten zieht. */
export function geglaettet(alt: Achsen | null, neu: Achsen, anteil: number): Achsen {
  if (!alt || mal(alt.vorn, neu.vorn) < 0) return neu;
  const vorn = eins(summe(alt.vorn, 1 - anteil, neu.vorn, anteil));
  const roh = summe(alt.oben, 1 - anteil, neu.oben, anteil);
  const oben = eins(summe(roh, 1, vorn, -mal(roh, vorn)));
  const rechts: Vektor = [vorn[1] * oben[2] - vorn[2] * oben[1], vorn[2] * oben[0] - vorn[0] * oben[2], vorn[0] * oben[1] - vorn[1] * oben[0]];
  return { vorn, rechts, oben };
}

/** Richtung, Höhe und Schräglage für die Karte, mit den Berichtigungen aus Kompass und Stern */
export function blickrichtung(a: Achsen, versatz = 0, hub = 0): Pick<Ansicht, "azimut" | "hoehe"> & { rolle: number } {
  const [azimut, hoehe] = [azimutVon(a.vorn), hoeheVon(a.vorn)];
  const waagerecht: Vektor = [Math.cos(azimut * GRAD), -Math.sin(azimut * GRAD), 0];
  const senkrecht = blickvektor(hoehe + 90, azimut);
  const rolle = Math.atan2(mal(a.oben, waagerecht), mal(a.oben, senkrecht)) / GRAD;
  return { azimut: (azimut + versatz + 720) % 360, hoehe: klemmen(hoehe + hub, -90, 90), rolle };
}

/** Wie schräg die Rückseite des Geräts liegt; 0 ist waagerecht */
export function neigung(d: Drehung): number {
  const z = Math.acos(klemmen(geraeteachsen(d)[2][2], -1, 1)) / GRAD;
  return Math.min(z, 180 - z);
}

/** Steht die Oberkante zu steil, weiß der Kompass nicht mehr, wohin sie zeigt. */
const FLACH = 0.64;
/**
 * Um wie viel Grad alpha gegen Norden verdreht ist, nach dem Kurs der Oberkante. `null`, wenn das Gerät zu steil steht oder
 * über Kopf gehalten wird: Dann ist nicht sicher, welche Seite der Kompass meint.
 */
export function versatzNachKurs(d: Drehung, kurs: number): number | null {
  const [, oberkante, heraus] = geraeteachsen(d);
  return heraus[2] <= 0 || Math.hypot(oberkante[0], oberkante[1]) < FLACH ? null : winkel(kurs, azimutVon(oberkante));
}
/** Dasselbe, wenn eine zweite Meldung schon nach Norden ausgerichtet ist: Es zählt die Achse, die am flachsten liegt. */
export function versatzNachNorden(d: Drehung, norden: Drehung): number {
  const [a, b] = [geraeteachsen(d), geraeteachsen(norden)];
  const flach = [0, 1, 2].reduce((m, i) => (Math.abs(b[i]![2]) < Math.abs(b[m]![2]) ? i : m), 0);
  return winkel(azimutVon(b[flach]!), azimutVon(a[flach]!));
}
