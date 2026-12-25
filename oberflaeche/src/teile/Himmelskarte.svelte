<script lang="ts">
  // Karte des Himmels mit allem, was Zeiger und Finger daran tun. Welche Bilder sie zeigt, sagt, wer sie benutzt.
  import { Bildvorrat } from "../lib/bildvorrat.svelte";
  import { DREHUNG, h, MOND, SONNE } from "../lib/himmel.svelte";
  import { richtung, uhrzeit, zahl } from "../lib/format";
  import { sterne as sterneHolen } from "../lib/huelle";
  import { Karte, type Himmelsbild, type Kartendaten } from "../lib/karte";
  import { achsen, blickvektor, geschoben, gezoomt, mal, projektion } from "../lib/projektion";
  import { z } from "../lib/zustand.svelte";

  const STUNDE = 3_600_000;
  const KLICK = 4;

  let { mond = "/mond.png", bildZu = () => null, eigene = () => [], folgt = false }: {
    mond?: string;
    bildZu?: (artikel: string) => HTMLImageElement | null;
    eigene?: () => Himmelsbild[];
    /** Der Blick folgt dem Gerät; ziehen ändert ihn dann nicht */
    folgt?: boolean;
  } = $props();

  const vorrat = new Bildvorrat();
  let leinwand: HTMLCanvasElement;
  let rahmen: HTMLDivElement;
  let masse = $state({ breite: 1, hoehe: 1 });
  let sterne = $state.raw<Float32Array | null>(null);
  let schrift = $state(false);
  let karte: Karte | null = null;
  const e = $derived(z.einstellungen);

  $effect(() => {
    const messen = new ResizeObserver(() => (masse = { breite: rahmen.clientWidth, hoehe: rahmen.clientHeight }));
    messen.observe(rahmen);
    void sterneHolen().then((s) => (sterne = s));
    // Ohne geladene Schrift fiele die erste Zeichnung auf eine andere zurück
    void Promise.all(["500 13px Barlow", "600 16px Barlow"].map((s) => document.fonts.load(s))).then(() => (schrift = true));
    return () => messen.disconnect();
  });

  const dunkel = $derived.by<Kartendaten["dunkel"]>(() => {
    const n = h.nacht?.dunkel;
    if (!n) return null;
    const an = (zeit: number) => h.sternzeit + (zeit - h.zeit) * DREHUNG;
    const erste = Math.ceil(n.von / STUNDE) * STUNDE;
    const stunden = [];
    for (let t = erste; t <= n.bis; t += STUNDE) stunden.push({ sternzeit: an(t), text: uhrzeit(t) });
    return { von: an(n.von), bis: an(n.bis), stunden };
  });

  $effect(() => {
    const { breite, hoehe } = masse;
    if (!h.lage || !schrift || Math.min(breite, hoehe) < 80) return;
    const f = devicePixelRatio;
    const [pb, ph] = [Math.round(breite * f), Math.round(hoehe * f)];
    if (leinwand.width !== pb || leinwand.height !== ph) [leinwand.width, leinwand.height] = [pb, ph];
    const g = leinwand.getContext("2d")!;
    g.setTransform(f, 0, 0, f, 0, 0);
    karte = new Karte(g, breite, hoehe, {
      art: e.karte, ansicht: h.ansicht, ort: e.ort, sternzeit: h.sternzeit, lage: h.lage,
      objekte: h.passende, sterne: e.sterne ? sterne : null, sternnamen: z.fest.sternnamen,
      sternbilder: e.sternbilder || h.sternbild ? z.fest.sternbilder : null, gitter: e.gitter, hervor: h.sternbild,
      ziel: h.ziel && h.stelle ? { objekt: h.ziel, ...h.stelle } : null,
      sichtfeld: h.sichtfeld, dunkel, bild: bildZu, aufnahmen: eigene(), mond: vorrat.holen("mond", mond),
    });
    karte.zeichnen();
  });

  /** Wo das Ziel steht, wenn es nicht im Bild ist: Winkel des Pfeils, der dorthin zeigt */
  const pfeil = $derived.by(() => {
    if (e.karte === "kuppel" || !h.zielblick || !h.ziel) return null;
    const { hoehe, azimut } = h.zielblick;
    const v = blickvektor(hoehe, azimut);
    const p = projektion(e.karte, h.ansicht, masse.breite, masse.hoehe).hin(v);
    if (p && p.x > 0 && p.y > 0 && p.x < masse.breite && p.y < masse.hoehe) return null;
    const unten = hoehe < 0;
    if (e.karte === "himmel") {
      const { rechts, oben } = achsen(h.ansicht);
      return { winkel: Math.atan2(-mal(v, oben), mal(v, rechts)), unten };
    }
    const quer = ((azimut - h.ansicht.azimut + 540) % 360) - 180;
    return { winkel: Math.atan2(h.ansicht.hoehe - hoehe, quer), unten };
  });
  const blick = $derived(
    e.karte === "kuppel"
      ? h.ansicht.zoom > 1.01 ? `${zahl(h.ansicht.zoom, 1)}-fach` : ""
      : `${richtung(h.ansicht.azimut)}, ${zahl(h.ansicht.hoehe)}° hoch, ${zahl(h.ansicht.weite)}° weit`,
  );
  const ort = (x: MouseEvent) => {
    const r = rahmen.getBoundingClientRect();
    return { x: x.clientX - r.x, y: x.clientY - r.y };
  };
  const mitte = () => ({ x: masse.breite / 2, y: masse.hoehe / 2 });
  function rad(x: WheelEvent) {
    x.preventDefault();
    const faktor = Math.exp(-x.deltaY * (x.ctrlKey ? 0.012 : 0.003));
    h.ansicht = gezoomt(e.karte, h.ansicht, faktor, folgt ? mitte() : ort(x), masse.breite, masse.hoehe);
  }
  type Punkt = { x: number; y: number };
  const finger = new Map<number, Punkt>();
  let start: Punkt | null = null;
  let zieht = $state(false);
  /** Mitte und Abstand der beiden Finger */
  const griff = () => {
    const [a, b] = [...finger.values()] as [Punkt, Punkt];
    return { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, weit: Math.max(20, Math.hypot(a.x - b.x, a.y - b.y)) };
  };
  function schieben(von: Punkt, nach: Punkt) {
    if (!folgt) h.ansicht = geschoben(e.karte, h.ansicht, nach.x - von.x, nach.y - von.y, masse.breite, masse.hoehe);
  }
  function druecken(x: PointerEvent) {
    if (finger.size === 2) return;
    leinwand.setPointerCapture(x.pointerId);
    finger.set(x.pointerId, ort(x));
    // Zwei Finger wählen nichts aus
    [start, zieht] = finger.size === 1 ? [ort(x), false] : [null, true];
  }
  function ziehen(x: PointerEvent) {
    const vorher = finger.get(x.pointerId);
    if (!vorher) return;
    const p = ort(x);
    if (finger.size === 2) {
      const alt = griff();
      finger.set(x.pointerId, p);
      const neu = griff();
      schieben(alt, neu);
      h.ansicht = gezoomt(e.karte, h.ansicht, neu.weit / alt.weit, folgt ? mitte() : neu, masse.breite, masse.hoehe);
      return;
    }
    if (!zieht && start && Math.hypot(p.x - start.x, p.y - start.y) < KLICK) return;
    zieht = true;
    finger.set(x.pointerId, p);
    schieben(vorher, p);
  }
  function loslassen(x: PointerEvent) {
    if (!finger.delete(x.pointerId)) return;
    const klick = start && !zieht;
    if (finger.size === 0) zieht = false;
    start = null;
    if (!klick) return;
    const fund = karte?.finden(ort(x));
    if (!fund) return;
    if (fund.art === "stern") void h.stern(fund.nummer);
    else h.waehlen(fund.art === "sonne" ? SONNE : fund.art === "mond" ? MOND : fund.objekt);
  }
  function abgebrochen(x: PointerEvent) {
    finger.delete(x.pointerId);
    [start, zieht] = [null, finger.size > 0];
  }
</script>

<div class="schirm himmel" bind:this={rahmen}>
  <canvas
    bind:this={leinwand} class={["voll-aus greifbar", { zieht }]}
    onwheel={rad} onpointerdown={druecken} onpointermove={ziehen} onpointerup={loslassen}
    onpointercancel={abgebrochen}
  ></canvas>
  {#if blick || pfeil}
    <div class="schild oben">
      <span class="zahl">{blick}</span>
      {#if pfeil}
        {#if folgt}<b class="wegweiser"><i class="fa-solid fa-arrow-right" style:transform="rotate({pfeil.winkel}rad)"></i>{h.ziel!.name}</b>
        {:else}
          <button class="taste flach" onclick={() => h.aufsZiel()} title={pfeil.unten ? "Steht unter dem Horizont" : "Dorthin schauen"}>
            <i class="fa-solid fa-arrow-right" style:transform="rotate({pfeil.winkel}rad)"></i>{h.ziel!.name}
          </button>
        {/if}
      {/if}
    </div>
  {/if}
</div>
