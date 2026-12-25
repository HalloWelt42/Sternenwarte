<script lang="ts">
  // Tonwertkurve über der Verteilung der Helligkeiten. Klick setzt einen Punkt, Doppelklick entfernt ihn.
  import { d } from "../lib/dunkelkammer.svelte";
  import { eingefuegt, kurve, verschoben, type Punkt } from "../lib/kurve";

  const [B, H] = [300, 190];
  const NAHE = 12;
  let feld: SVGSVGElement;
  let griff = $state<number | null>(null);
  let gewaehlt = $state<number | null>(null);

  const punkte = $derived((d.werte?.kurve ?? [[0, 0], [1, 1]]) as Punkt[]);
  const linie = $derived.by(() => {
    const f = kurve(punkte);
    return `M${Array.from({ length: 101 }, (_, i) => `${(i / 100) * B} ${(H - f(i / 100) * H).toFixed(1)}`).join("L")}`;
  });
  const berg = $derived(
    d.verteilung ? `M0 ${H}L${Array.from(d.verteilung, (v, i) => `${(((i + 0.5) / d.verteilung!.length) * B).toFixed(1)} ${(H - Math.sqrt(v) * (H - 8)).toFixed(1)}`).join("L")}L${B} ${H}Z` : "",
  );

  const stelle = (e: PointerEvent | MouseEvent) => {
    const r = feld.getBoundingClientRect();
    return { x: (e.clientX - r.x) / r.width, y: 1 - (e.clientY - r.y) / r.height, r };
  };
  function naechster(e: MouseEvent): number {
    const { x, y, r } = stelle(e);
    return punkte.findIndex((p) => Math.hypot((p[0] - x) * r.width, (p[1] - y) * r.height) < NAHE);
  }
  function fassen(e: PointerEvent) {
    feld.setPointerCapture(e.pointerId);
    let i = naechster(e);
    if (i < 0) {
      const { x, y } = stelle(e);
      const neu = eingefuegt(punkte, x, y);
      if (!neu) return;
      d.entwickeln({ kurve: neu.punkte });
      i = neu.stelle;
    }
    griff = gewaehlt = i;
  }
  function ziehen(e: PointerEvent) {
    if (griff === null) return;
    const { x, y } = stelle(e);
    d.entwickeln({ kurve: verschoben(punkte, griff, x, y) });
  }
  function entfernen(i: number) {
    if (i > 0 && i < punkte.length - 1) d.entwickeln({ kurve: punkte.filter((_, k) => k !== i) });
    gewaehlt = null;
  }
  function taste(e: KeyboardEvent) {
    if (gewaehlt !== null && (e.key === "Backspace" || e.key === "Delete")) entfernen(gewaehlt);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<svg
  viewBox="0 0 {B} {H}" class="kurve" bind:this={feld} role="application" aria-label="Tonwertkurve" tabindex="0"
  onpointerdown={fassen} onpointermove={ziehen} onpointerup={() => (griff = null)} onpointercancel={() => (griff = null)}
  ondblclick={(e) => entfernen(naechster(e))} onkeydown={taste}
>
  <title>Klicken setzt einen Punkt, Doppelklick entfernt ihn</title>
  <path d={berg} class="berg" />
  <path d="M75 0V{H}M150 0V{H}M225 0V{H}M0 47.5H{B}M0 95H{B}M0 142.5H{B}" class="netz" />
  <path d={linie} class="linie" />
  {#each punkte as p, i (i)}<circle cx={p[0] * B} cy={H - p[1] * H} r={gewaehlt === i ? 7 : 5} />{/each}
</svg>
