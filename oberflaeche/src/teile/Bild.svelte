<script lang="ts">
  // Die Bildfläche: lädt, was gebraucht wird, hält beide Seiten aktuell und setzt Maus und Trackpad um
  import type { Bildstand } from "../vertrag/Bildstand";
  import type { Entwicklung } from "../vertrag/Entwicklung";
  import { Bildflaeche, type Seite } from "../lib/bildflaeche";
  import { d } from "../lib/dunkelkammer.svelte";
  import { strecke } from "../lib/ziehen";
  import { bildadresse, fragen, rohdaten } from "../lib/huelle";
  import { neueste } from "../lib/neueste";

  /** Werte vor der Tafel: Anteil überbelichteter Pixel und die Verteilung */
  const VERTEILUNG = 128;

  let leinwand: HTMLCanvasElement;
  let rahmen: HTMLDivElement;
  let zeichner = $state.raw<Bildflaeche | null>(null);
  // Gezeigt wird eine Seite erst, wenn Bild und Tafel zusammenpassen
  let rechts = $state.raw<Seite | null>(null);
  let links = $state.raw<Seite | null>(null);

  $effect(() => {
    try {
      zeichner = d.zeichner = new Bildflaeche(leinwand);
    } catch (grund) {
      d.fehler = String(grund);
    }
    const messen = new ResizeObserver(() => {
      const f = devicePixelRatio;
      d.flaeche = { breite: Math.max(1, Math.round(rahmen.clientWidth * f)), hoehe: Math.max(1, Math.round(rahmen.clientHeight * f)) };
    });
    messen.observe(rahmen);
    return () => {
      messen.disconnect();
      d.zeichner = null;
    };
  });

  async function bereitstellen(platz: 0 | 1, quelle: string, werte: Entwicklung): Promise<Seite | null> {
    if (!zeichner) return null;
    if (!zeichner.hat(quelle) || !d.staende[quelle]) {
      const stand = await fragen<Bildstand>("bild_laden", { bild: quelle });
      zeichner.bildLegen(quelle, stand.breite, stand.hoehe, await rohdaten(bildadresse(quelle)));
      d.staende[quelle] = stand;
    }
    const antwort = new Float32Array(await fragen<ArrayBuffer>("entwickeln", { bild: quelle, werte }));
    zeichner.tafelLegen(platz, antwort.subarray(1 + VERTEILUNG));
    if (platz === 0) {
      d.ueberbelichtet = antwort[0]!;
      d.verteilung = antwort.slice(1, 1 + VERTEILUNG);
    }
    return { bild: quelle, tafel: platz, farbe: werte.farbe };
  }

  const rechtsHolen = neueste(async (quelle: string, werte: Entwicklung) => {
    d.laedt = !zeichner?.hat(quelle);
    try {
      const seite = await bereitstellen(0, quelle, werte);
      if (quelle === d.quelle) [rechts, d.fehler] = [seite, null];
    } catch (grund) {
      if (quelle === d.quelle) [rechts, d.fehler] = [null, String(grund)];
    }
    d.laedt = false;
  });
  const linksHolen = neueste(async (quelle: string, werte: Entwicklung) => {
    links = await bereitstellen(1, quelle, werte);
  });

  $effect(() => {
    void d.anstoss;
    if (zeichner && d.quelle && d.werte) rechtsHolen(d.quelle, $state.snapshot(d.werte));
  });
  $effect(() => {
    void d.anstoss;
    if (zeichner && d.vorher) linksHolen(d.vorher.quelle, $state.snapshot(d.vorher.werte));
    else links = null;
  });
  $effect(() => {
    const { breite, hoehe } = d.flaeche;
    if (!zeichner) return;
    if (leinwand.width !== breite) leinwand.width = breite;
    if (leinwand.height !== hoehe) leinwand.height = hoehe;
    const lage = { ausrichtung: d.lage, massstab: d.massstab, x: d.ansicht.x, y: d.ansicht.y, marken: d.marken };
    if (rechts && rechts.bild === d.quelle) zeichner.zeichnen(rechts, lage, d.vergleich ? links : null, d.teiler);
    else zeichner.zeichnen({ bild: "", tafel: 0, farbe: 1 }, lage);
  });

  const vonMitte = (e: MouseEvent) => {
    const r = rahmen.getBoundingClientRect();
    return [(e.clientX - r.x - r.width / 2) * devicePixelRatio, (e.clientY - r.y - r.height / 2) * devicePixelRatio] as const;
  };

  function rad(e: WheelEvent) {
    e.preventDefault();
    // Spreizen auf dem Trackpad kommt als Rad mit gedrückter Steuerungstaste an
    d.zoomen(Math.exp(-e.deltaY * (e.ctrlKey ? 0.012 : 0.003)), ...vonMitte(e));
  }
  let zieht = $state(false);
  const weg = strecke();
  function ziehen(e: PointerEvent) {
    if (!zieht) return;
    const [x, y] = weg.weiter(e);
    d.schieben(x * devicePixelRatio, y * devicePixelRatio);
  }
  function doppelt(e: MouseEvent) {
    if (d.ansicht.massstab === null) d.zoomen(1 / d.massstab, ...vonMitte(e));
    else d.einpassen();
  }
  function teilen(e: PointerEvent) {
    const r = rahmen.getBoundingClientRect();
    if (e.buttons & 1) d.teiler = Math.min(0.98, Math.max(0.02, (e.clientX - r.x) / r.width));
  }
  const fassen = (e: PointerEvent) => (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
</script>

<div class="schirm" bind:this={rahmen}>
  <canvas
    bind:this={leinwand}
    class={["voll-aus", { greifbar: d.ansicht.massstab !== null, zieht }]}
    onwheel={rad}
    onpointerdown={(e) => (fassen(e), weg.beginnen(e), (zieht = true))}
    onpointermove={ziehen}
    onpointerup={() => (zieht = false)}
    onpointercancel={() => (zieht = false)}
    ondblclick={doppelt}
  ></canvas>
  {#if d.vorher && rechts}
    <span class="schild" style:left="0.6rem">{d.vorher.name}</span>
    <span class="schild" style:right="0.6rem">{d.name}</span>
    <div
      class="teiler" role="slider" tabindex="0" aria-label="Vergleich verschieben" aria-valuenow={Math.round(d.teiler * 100)}
      style:left="{d.teiler * 100}%"
      onpointerdown={fassen}
      onpointermove={teilen}
      onkeydown={(e) => {
        if (e.key === "ArrowLeft") d.teiler = Math.max(0.02, d.teiler - 0.02);
        if (e.key === "ArrowRight") d.teiler = Math.min(0.98, d.teiler + 0.02);
      }}
    ><i class="fa-solid fa-left-right"></i></div>
  {/if}
  {#if d.fehler}<div class="hinweis"><i class="fa-solid fa-triangle-exclamation mittel"></i>{d.fehler}</div>
  {:else if d.laedt}<div class="hinweis spaet"><i class="fa-solid fa-spinner fa-spin"></i>Lädt</div>{/if}
</div>
