<script lang="ts">
  import { DREHUNG, h, MOND, SONNE } from "../lib/himmel.svelte";
  import { richtung, uhrzeit, zahl } from "../lib/format";
  import { sterne as sterneHolen, vorschauadresse, wissensadresse } from "../lib/huelle";
  import { Karte, type Himmelsbild, type Kartendaten } from "../lib/karte";
  import { azimutVon, drehung, geschoben, gezoomt, hoeheVon, projektion, richtungsvektor } from "../lib/projektion";
  import { tun } from "../lib/tun.svelte";
  import { w } from "../lib/wissen.svelte";
  import { strecke } from "../lib/ziehen";
  import { z } from "../lib/zustand.svelte";

  const STUNDE = 3_600_000;
  const KLICK = 4;

  let leinwand: HTMLCanvasElement;
  let rahmen: HTMLDivElement;
  let masse = $state({ breite: 1, hoehe: 1 });
  let sterne = $state.raw<Float32Array | null>(null);
  let schrift = $state(false);
  // Bilder kommen nach und nach; jedes neue zeichnet die Karte noch einmal
  let angekommen = $state(0);
  const bilder = new Map<string, HTMLImageElement | null>();
  let karte: Karte | null = null;
  const e = $derived(z.einstellungen);

  function laden(schluessel: string, adresse: string): HTMLImageElement | null {
    if (!bilder.has(schluessel)) {
      bilder.set(schluessel, null);
      const b = new Image();
      b.onload = () => {
        bilder.set(schluessel, b);
        angekommen += 1;
      };
      b.src = adresse;
    }
    return bilder.get(schluessel) ?? null;
  }
  // Was sich nicht laden ließ, bekommt nach einer Änderung am Wissen noch eine Gelegenheit
  const bildZu = (artikel: string) => (w.vorhanden.has(artikel) ? laden(`${artikel}|${w.bildstand}`, wissensadresse(artikel, 400, "-", w.bildstand)) : null);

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

  /** Eigene Aufnahmen mit bekannter Stelle; Mond und Planeten sind längst weitergewandert. Je Objekt zählt die neueste. */
  const aufnahmen = $derived.by(() => {
    if (!e.aufnahmen || !h.felder) return [];
    const je = new Map<string, (typeof z.bestand.aufnahmen)[number]>();
    for (const a of z.bestand.aufnahmen) {
      const k = a.objekt?.id ?? a.aufnahme.kennung;
      if (!a.nah && a.aufnahme.ra !== null && a.aufnahme.dec !== null && !je.has(k)) je.set(k, a);
    }
    return [...je.values()].reverse();
  });
  const himmelsbilder = (): Himmelsbild[] =>
    aufnahmen.map(({ aufnahme: a, objekt }) => {
      const mitte = new Date(a.beginn.replace(" ", "T")).getTime() + ((a.sekunden ?? 0) * a.bilder * 1000) / 2;
      return {
        objekt: objekt?.id ?? null, ra: a.ra!, dec: a.dec!, sternzeit: h.sternzeit + (mitte - h.zeit) * DREHUNG,
        feld: h.felder![a.kamera === "WIDE" ? 1 : 0]!, bild: laden(`eigen|${a.kennung}`, vorschauadresse(a.kennung)),
      };
    });

  $effect(() => {
    void angekommen;
    const { breite, hoehe } = masse;
    if (!h.lage || !schrift || Math.min(breite, hoehe) < 80) return;
    const f = devicePixelRatio;
    leinwand.width = Math.round(breite * f);
    leinwand.height = Math.round(hoehe * f);
    const g = leinwand.getContext("2d")!;
    g.scale(f, f);
    karte = new Karte(g, breite, hoehe, {
      art: e.karte, ansicht: h.ansicht, ort: e.ort, sternzeit: h.sternzeit, lage: h.lage,
      objekte: h.passende, sterne: e.sterne ? sterne : null, sternnamen: z.fest.sternnamen,
      sternbilder: e.sternbilder || h.sternbild ? z.fest.sternbilder : null, gitter: e.gitter, hervor: h.sternbild,
      ziel: h.ziel && h.stelle ? { objekt: h.ziel, ...h.stelle } : null,
      sichtfeld: h.sichtfeld, dunkel, bild: bildZu, aufnahmen: himmelsbilder(), mond: laden("mond", "/mond.png"),
    });
    karte.zeichnen();
  });

  /** Wo das Ziel steht, wenn es nicht im Bild ist: Winkel des Pfeils, der dorthin zeigt */
  const pfeil = $derived.by(() => {
    if (e.karte === "kuppel" || !h.stelle || !h.ziel) return null;
    const v = drehung(h.sternzeit, e.ort)(richtungsvektor(h.stelle.ra, h.stelle.dec));
    const [hoehe, azimut] = [hoeheVon(v), azimutVon(v)];
    const p = projektion(e.karte, h.ansicht, masse.breite, masse.hoehe).hin(v);
    if (p && p.x > 0 && p.y > 0 && p.x < masse.breite && p.y < masse.hoehe) return null;
    const quer = ((azimut - h.ansicht.azimut + 540) % 360) - 180;
    return { winkel: Math.atan2(h.ansicht.hoehe - hoehe, quer), unten: hoehe < 0 };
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
  function rad(x: WheelEvent) {
    x.preventDefault();
    const faktor = Math.exp(-x.deltaY * (x.ctrlKey ? 0.012 : 0.003));
    h.ansicht = gezoomt(e.karte, h.ansicht, faktor, ort(x), masse.breite, masse.hoehe);
  }
  let start: { x: number; y: number } | null = null;
  let zieht = $state(false);
  const weg = strecke();
  function druecken(x: PointerEvent) {
    leinwand.setPointerCapture(x.pointerId);
    start = ort(x);
    weg.beginnen(x);
  }
  function ziehen(x: PointerEvent) {
    if (!start) return;
    const p = ort(x);
    if (!zieht && Math.hypot(p.x - start.x, p.y - start.y) < KLICK) return;
    zieht = true;
    h.ansicht = geschoben(e.karte, h.ansicht, ...weg.weiter(x), masse.breite, masse.hoehe);
  }
  function loslassen(x: PointerEvent) {
    const klick = start && !zieht;
    [start, zieht] = [null, false];
    if (!klick) return;
    const fund = karte?.finden(ort(x));
    if (!fund) return;
    if (fund.art === "stern") void h.stern(fund.nummer);
    else h.waehlen(fund.art === "sonne" ? SONNE : fund.art === "mond" ? MOND : fund.objekt);
  }
</script>

<div class="schirm himmel" bind:this={rahmen}>
  <canvas
    bind:this={leinwand} class={["voll-aus greifbar", { zieht }]}
    onwheel={rad} onpointerdown={druecken} onpointermove={ziehen} onpointerup={loslassen}
    onpointercancel={() => ([start, zieht] = [null, false])}
  ></canvas>
  {#if blick || pfeil}
    <div class="schild oben">
      <span class="zahl">{blick}</span>
      {#if pfeil}
        <button class="taste flach" onclick={() => tun("zentrieren")} title={pfeil.unten ? "Steht unter dem Horizont" : "Dorthin schauen"}>
          <i class="fa-solid fa-arrow-right" style:transform="rotate({pfeil.winkel}rad)"></i>{h.ziel!.name}
        </button>
      {/if}
    </div>
  {/if}
</div>
