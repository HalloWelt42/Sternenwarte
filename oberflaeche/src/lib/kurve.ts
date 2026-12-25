// Tonwertkurve, gerechnet wie im Kern (kern/src/entwickeln/kurve.rs), hier nur zum Zeichnen

export type Punkt = [number, number];

export function kurve(p: Punkt[]): (x: number) => number {
  const sehnen = p.slice(1).map((q, i) => (q[1] - p[i]![1]) / (q[0] - p[i]![0]));
  const m = p.map((_, i) => {
    const [a, b] = [sehnen[i - 1] ?? sehnen[i]!, sehnen[i] ?? sehnen[i - 1]!];
    return a * b <= 0 ? 0 : (a + b) / 2;
  });
  sehnen.forEach((d, i) => {
    if (d === 0) return void (m[i] = m[i + 1] = 0);
    const [a, b] = [m[i]! / d, m[i + 1]! / d];
    const s = a * a + b * b;
    if (s > 9) {
      const k = 3 / Math.sqrt(s);
      m[i] = k * a * d;
      m[i + 1] = k * b * d;
    }
  });
  return (x) => {
    const z = Math.min(p.at(-1)![0], Math.max(p[0]![0], x));
    let i = 0;
    while (i < p.length - 2 && z > p[i + 1]![0]) i += 1;
    const [[x0, y0], [x1, y1]] = [p[i]!, p[i + 1]!];
    const h = x1 - x0;
    const t = (z - x0) / h;
    const [t2, t3] = [t * t, t * t * t];
    const y = (2 * t3 - 3 * t2 + 1) * y0 + (t3 - 2 * t2 + t) * h * m[i]! + (3 * t2 - 2 * t3) * y1 + (t3 - t2) * h * m[i + 1]!;
    return Math.min(1, Math.max(0, y));
  };
}

/** Verschiebt einen Punkt; er überholt seine Nachbarn nicht, und die äußeren bleiben an ihrem Rand. */
export function verschoben(p: Punkt[], i: number, x: number, y: number): Punkt[] {
  const rand = i === 0 || i === p.length - 1;
  const zwischen = Math.min(p[i + 1]?.[0]! - 0.01, Math.max(p[i - 1]?.[0]! + 0.01, x));
  const neu: Punkt = [rand ? p[i]![0] : zwischen, Math.min(1, Math.max(0, y))];
  return p.map((q, k) => (k === i ? neu : q));
}

export function eingefuegt(p: Punkt[], x: number, y: number): { punkte: Punkt[]; stelle: number } | null {
  const stelle = p.findIndex((q) => q[0] > x);
  if (stelle < 1 || x - p[stelle - 1]![0] < 0.01 || p[stelle]![0] - x < 0.01) return null;
  return { punkte: [...p.slice(0, stelle), [x, Math.min(1, Math.max(0, y))], ...p.slice(stelle)], stelle };
}
