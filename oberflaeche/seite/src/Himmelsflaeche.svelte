<script lang="ts">
  // Der Himmel über Berlin im Zeitraffer, gezeichnet mit der Karte und den drei Kugeln der App. Ziehen dreht den Blick,
  // an den Kugeln dreht es die Kugeln.
  import { Karte } from "../../src/lib/karte";
  import { kugelZeichnen, RUHELAGE } from "../../src/lib/kugel";
  import { azimutVon, blickvektor, drehung, hoeheVon, klemmen, richtungsvektor } from "../../src/lib/projektion";
  import type { Objekt } from "../../src/vertrag/Objekt";
  import type { Stelle } from "../../src/vertrag/Stelle";
  import { kartendaten, laden, lageZu, spanne, type Himmel } from "./himmel";

  const ZIEL = "Orionnebel";
  /** Himmelsstunden je Sekunde: nachts gemächlich, am Tag schnell vorbei */
  const [NACHT, TAG] = [0.3, 1.8];
  const STUNDE = 3_600_000;
  const WINDROSE = ["N", "NO", "O", "SO", "S", "SW", "W", "NW"];
  const uhrzeit = new Intl.DateTimeFormat("de-DE", { weekday: "short", day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit", timeZone: "Europe/Berlin" });

  let flaeche: HTMLCanvasElement;
  let kugeln = $state<HTMLCanvasElement[]>([]);
  let himmel = $state.raw<Himmel | null>(null);
  let mond = $state.raw<HTMLImageElement | null>(null);
  let seit = $state(3.5 * STUNDE);
  let spielt = $state(!matchMedia("(prefers-reduced-motion: reduce)").matches);
  let sichtbar = $state(true);
  let schrift = $state(false);
  let masse = $state({ breite: 0, hoehe: 0 });
  let kugelmass = $state({ breite: 0, hoehe: 0 });
  let blick = $state({ azimut: 158, hoehe: 27 });
  let haltung = $state({ ...RUHELAGE });

  $effect(() => {
    // Ohne die Daten bleibt der Grund der Seite stehen, alles andere geht trotzdem
    laden().then((h) => (himmel = h), (grund) => console.error("Himmelsdaten fehlen", grund));
    const bild = new Image();
    bild.onload = () => (mond = bild);
    bild.src = "./mond.png";
    void Promise.all(["500 13px Barlow", "600 16px Barlow"].map((s) => document.fonts.load(s))).then(() => (schrift = true));
    const messen = new ResizeObserver(() => {
      masse = { breite: flaeche.clientWidth, hoehe: flaeche.clientHeight };
      kugelmass = { breite: kugeln[0]?.clientWidth ?? 0, hoehe: kugeln[0]?.clientHeight ?? 0 };
    });
    messen.observe(flaeche);
    messen.observe(kugeln[0]!);
    const sehen = new IntersectionObserver(([e]) => (sichtbar = e!.isIntersecting));
    sehen.observe(flaeche);
    return () => {
      messen.disconnect();
      sehen.disconnect();
    };
  });

  const lage = $derived(himmel && lageZu(himmel, seit));
  const ziel = $derived.by<{ objekt: Objekt; ra: number; dec: number } | null>(() => {
    const objekt = himmel?.objekte.find((o) => o.name === ZIEL);
    return objekt ? { objekt, ra: objekt.ra, dec: objekt.dec } : null;
  });

  $effect(() => {
    if (!himmel || !spielt || !sichtbar) return;
    const daten = himmel;
    let vorher = performance.now();
    let nummer = requestAnimationFrame(function weiter(jetzt) {
      const vergangen = Math.min(100, jetzt - vorher) / 1000;
      vorher = jetzt;
      const hoch = lageZu(daten, seit).sonnenblick.hoehe;
      const tempo = NACHT + (TAG - NACHT) * klemmen((hoch + 6) / 8, 0, 1);
      seit = (seit + vergangen * tempo * STUNDE) % spanne(daten);
      nummer = requestAnimationFrame(weiter);
    });
    return () => cancelAnimationFrame(nummer);
  });

  function leinwand(feld: HTMLCanvasElement, breite: number, hoehe: number): CanvasRenderingContext2D {
    const f = Math.min(2, devicePixelRatio);
    const [b, h] = [Math.round(breite * f), Math.round(hoehe * f)];
    if (feld.width !== b || feld.height !== h) [feld.width, feld.height] = [b, h];
    const g = feld.getContext("2d")!;
    g.setTransform(f, 0, 0, f, 0, 0);
    return g;
  }
  $effect(() => {
    if (!himmel || !lage || !schrift || masse.breite < 40) return;
    const ansicht = { zoom: 1, x: 0, y: 0, weite: masse.breite < 700 ? 62 : 72, ...blick };
    const daten = { ...kartendaten(himmel, lage, ansicht, mond), ziel };
    new Karte(leinwand(flaeche, masse.breite, masse.hoehe), masse.breite, masse.hoehe, daten).zeichnen();
  });

  const gestirne = $derived([
    { name: ZIEL, icon: "crosshairs", farbe: "#ffd479", stelle: ziel as Stelle | null, phase: null },
    { name: "Sonne", icon: "sun", farbe: "#ff9f43", stelle: lage?.sonne ?? null, phase: null },
    { name: "Mond", icon: "moon", farbe: "#dfe6f0", stelle: lage?.mond ?? null, phase: lage?.phase ?? null },
  ]);
  const stand = (s: Stelle | null) => {
    if (!s || !lage || !himmel) return "";
    const v = drehung(lage.sternzeit, himmel.ort)(richtungsvektor(s.ra, s.dec));
    return `${Math.round(hoeheVon(v))}° ${WINDROSE[Math.round(azimutVon(v) / 45) % 8]}`;
  };
  $effect(() => {
    if (!himmel || !lage || !schrift || kugelmass.hoehe < 40) return;
    const { ort } = himmel;
    const { breite, hoehe } = kugelmass;
    gestirne.forEach((s, i) => {
      kugelZeichnen(leinwand(kugeln[i]!, breite, hoehe), breite, hoehe, {
        haltung, farbe: s.farbe, draht: "#c3d2ec", sternzeit: lage.sternzeit, ort, stelle: s.stelle, blick: { azimut: blick.azimut, halb: 45 }, phase: s.phase, mond,
      });
    });
  });

  let finger: { x: number; y: number } | null = null;
  function fassen(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    finger = { x: e.clientX, y: e.clientY };
  }
  const ziehen = (tun: (dx: number, dy: number) => void) => (e: PointerEvent) => {
    if (!finger) return;
    tun(e.clientX - finger.x, e.clientY - finger.y);
    finger = { x: e.clientX, y: e.clientY };
  };
  const loslassen = () => (finger = null);
  const umsehen = ziehen((dx, dy) => (blick = { azimut: azimutVon(blickvektor(0, blick.azimut - dx * 0.1)), hoehe: klemmen(blick.hoehe + dy * 0.08, 12, 80) }));
  const kippen = ziehen((dx, dy) => (haltung = { drehen: haltung.drehen - dx * 0.8, neigen: klemmen(haltung.neigen + dy * 0.6, 0, 90) }));
</script>

<canvas class="himmel" bind:this={flaeche} aria-label="Sternenhimmel über Berlin im Zeitraffer"
  onpointerdown={fassen} onpointermove={umsehen} onpointerup={loslassen} onpointercancel={loslassen}></canvas>

<div class="tafel">
  <!-- Drehen ist Zugabe; was die Kugeln zeigen, steht als Zahl darunter -->
  <div class="kugeln" role="presentation" onpointerdown={fassen} onpointermove={kippen} onpointerup={loslassen} onpointercancel={loslassen} ondblclick={() => (haltung = { ...RUHELAGE })}>
    {#each gestirne as s, i (s.name)}
      <div>
        <canvas bind:this={kugeln[i]}></canvas>
        <b><i class="fa-solid fa-{s.icon}"></i> {s.name}</b>
        <small>{stand(s.stelle)}</small>
      </div>
    {/each}
  </div>
  <div class="uhr">
    <button class="taste nur" title={spielt ? "Anhalten" : "Abspielen"} aria-label={spielt ? "Anhalten" : "Abspielen"} onclick={() => (spielt = !spielt)}>
      <i class="fa-solid fa-{spielt ? 'pause' : 'play'}"></i>
    </button>
    <span>{himmel ? uhrzeit.format(himmel.beginn + seit).replace(",", "") : ""}</span>
    <span class="leise">Berlin</span>
  </div>
</div>
