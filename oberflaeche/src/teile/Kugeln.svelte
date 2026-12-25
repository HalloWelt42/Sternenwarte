<script lang="ts">
  // Die drei Orientierungskugeln: Ziel, Sonne, Mond. Ziehen dreht und neigt alle gemeinsam, Doppelklick stellt sie
  // zurück, ein Klick auf Sonne oder Mond wählt sie als Ziel.
  import { h, MOND, SONNE } from "../lib/himmel.svelte";
  import { richtung, zahl } from "../lib/format";
  import { kugelZeichnen, RUHELAGE, type Kugeldaten } from "../lib/kugel";
  import { azimutVon, drehung, hoeheVon, klemmen, projektion, richtungsvektor } from "../lib/projektion";
  import { tun } from "../lib/tun.svelte";
  import { strecke } from "../lib/ziehen";
  import { z } from "../lib/zustand.svelte";

  const KLICK = 4;
  let felder = $state<HTMLCanvasElement[]>([]);
  let masse = $state({ breite: 0, hoehe: 0 });
  let schrift = $state(false);
  let mond = $state.raw<HTMLImageElement | null>(null);

  $effect(() => {
    const bild = new Image();
    bild.onload = () => (mond = bild);
    bild.src = "/mond.png";
    void document.fonts.load("600 13px Barlow").then(() => (schrift = true));
    const messen = new ResizeObserver(([e]) => (masse = { breite: e!.contentRect.width, hoehe: e!.contentRect.height }));
    messen.observe(felder[0]!);
    return () => messen.disconnect();
  });

  const kugeln = $derived([
    { name: h.ziel?.name ?? "Kein Ziel", icon: "crosshairs", farbe: z.dunkel ? "#ffd479" : "#a35c00", stelle: h.stelle, objekt: null },
    { name: "Sonne", icon: "sun", farbe: z.dunkel ? "#ff9f43" : "#d4540a", stelle: h.lage?.sonne ?? null, objekt: SONNE },
    { name: "Mond", icon: "moon", farbe: z.dunkel ? "#dfe6f0" : "#4d5a70", stelle: h.lage?.mond ?? null, objekt: MOND },
  ]);
  const stand = (stelle: Kugeldaten["stelle"]) => {
    if (!stelle) return "-";
    const v = drehung(h.sternzeit, z.einstellungen.ort)(richtungsvektor(stelle.ra, stelle.dec));
    return `${zahl(hoeheVon(v))}° ${richtung(azimutVon(v))}`;
  };
  const blick = $derived.by<Kugeldaten["blick"]>(() => {
    const art = z.einstellungen.karte;
    if (art === "kuppel") return null;
    // Halbe Breite des Ausschnitts; die Karte ist etwa anderthalbmal so breit wie hoch
    return { azimut: h.ansicht.azimut, halb: Math.min(90, (900 / projektion(art, h.ansicht, 900, 600).massstab) / 2) };
  });

  $effect(() => {
    if (!schrift || masse.hoehe < 40) return;
    const f = devicePixelRatio;
    kugeln.forEach((k, i) => {
      const feld = felder[i]!;
      feld.width = Math.round(masse.breite * f);
      feld.height = Math.round(masse.hoehe * f);
      const g = feld.getContext("2d")!;
      g.scale(f, f);
      kugelZeichnen(g, masse.breite, masse.hoehe, {
        haltung: h.haltung, farbe: k.farbe, draht: z.dunkel ? "#c3d2ec" : "#33425c", sternzeit: h.sternzeit, ort: z.einstellungen.ort, stelle: k.stelle,
        blick, phase: k.objekt === MOND ? (h.lage?.phase ?? null) : null, mond,
      });
    });
  });

  const weg = strecke();
  let gezogen: number | null = null;
  function druecken(e: PointerEvent) {
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    gezogen = 0;
    weg.beginnen(e);
  }
  function ziehen(e: PointerEvent) {
    if (gezogen === null) return;
    const [x, y] = weg.weiter(e);
    gezogen += Math.abs(x) + Math.abs(y);
    if (gezogen < KLICK) return;
    h.haltung = { drehen: h.haltung.drehen - x * 0.8, neigen: klemmen(h.haltung.neigen + y * 0.6, 0, 90) };
  }
  function loslassen(i: number) {
    const klick = gezogen !== null && gezogen < KLICK;
    gezogen = null;
    if (klick) waehlen(i);
  }
  function waehlen(i: number) {
    const objekt = kugeln[i]!.objekt;
    if (objekt) h.waehlen(objekt);
    else tun("zentrieren");
  }
</script>

<div class="kugeln">
  {#each kugeln as k, i (i)}
    <button
      title={k.objekt ? `${k.name} als Ziel wählen. Ziehen dreht alle drei, Doppelklick stellt sie zurück` : "Karte auf das Ziel richten. Ziehen dreht alle drei, Doppelklick stellt sie zurück"}
      onpointerdown={druecken} onpointermove={ziehen} onpointerup={() => loslassen(i)} onpointercancel={() => (gezogen = null)}
      ondblclick={() => (h.haltung = { ...RUHELAGE })}
      onkeydown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), waehlen(i))}
    >
      <canvas bind:this={felder[i]}></canvas>
      <b class="kurz"><i class="fa-solid fa-{k.icon}"></i> {k.name}</b>
      <small class="zahl">{stand(k.stelle)}</small>
    </button>
  {/each}
</div>
