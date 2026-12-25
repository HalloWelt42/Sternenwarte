<script lang="ts">
  // Höhe des Ziels von Mittag bis Mittag, dahinter Tag, Dämmerung und Nacht. Ziehen stellt die Zeit.
  import { tag, uhrzeit } from "../lib/format";
  import { h } from "../lib/himmel.svelte";

  let { hinweis, farbe }: { hinweis: string; farbe: string } = $props();
  const [B, H] = [320, 112];
  const n = $derived(h.nacht);
  let feld = $state<SVGSVGElement>();

  const y = (hoehe: number) => H - Math.max(0, hoehe) * (H / 92);
  const weg = (werte: number[]) => `M${werte.map((a, i) => `${((i / (werte.length - 1)) * B).toFixed(1)} ${y(a).toFixed(1)}`).join("L")}`;
  const jetzt = $derived(n ? ((h.zeit - n.von) / 86_400_000) * B : 0);
  const hoehe = $derived.by(() => {
    if (!n) return 0;
    const i = Math.min(n.ziel.length - 2, Math.max(0, (h.zeit - n.von) / n.schritt));
    const k = Math.floor(i);
    return n.ziel[k]! + (n.ziel[k + 1]! - n.ziel[k]!) * (i - k);
  });
  const wolken = $derived(h.wetter?.stunden.filter(([t]) => t >= h.mittag && t <= h.mittag + 86_400_000) ?? []);
  /** Tageslicht als Verlauf: voll über dem Horizont, ganz aus bei -18 Grad */
  const licht = $derived(n?.sonne.filter((_, i) => i % 4 === 0).map((s) => Math.min(1, Math.max(0, (s + 18) / 18))) ?? []);

  let zieht = false;
  function fassen(e: PointerEvent) {
    feld!.setPointerCapture(e.pointerId);
    zieht = true;
    stellen(e);
  }
  function stellen(e: PointerEvent) {
    if (!n || !feld || !zieht) return;
    const r = feld.getBoundingClientRect();
    h.stellen(n.von + Math.min(0.9999, Math.max(0, (e.clientX - r.x) / r.width)) * 86_400_000);
  }
</script>

<div>
  <div class="reihe"><b class="dehnen kurz">Nacht zum {tag(h.mittag + 86_400_000)}</b><span class={farbe}>{hinweis}</span></div>
  <svg
    viewBox="0 0 {B} 132" class="nacht" bind:this={feld} role="presentation"
    onpointerdown={fassen} onpointermove={stellen} onpointerup={() => (zieht = false)} onpointercancel={() => (zieht = false)}
  >
    <defs>
      <linearGradient id="tageslicht">{#each licht as l, i (i)}<stop offset={i / (licht.length - 1)} stop-color="#4d79b8" stop-opacity={l} />{/each}</linearGradient>
      <clipPath id="nachtfeld"><rect width={B} height={H} rx="4" /></clipPath>
    </defs>
    <g clip-path="url(#nachtfeld)">
      <rect width={B} height={H} fill="#0b0d10" /><rect width={B} height={H} fill="url(#tageslicht)" />
      {#each wolken as [t, w] (t)}<rect x={((t - h.mittag) / 86_400_000) * B - B / 48} width={B / 24} shape-rendering="crispEdges" height="7" fill="#c9ced6" opacity={w / 100} />{/each}
      <path d="M0 {y(30)}H{B}" class="marke" />
      {#if n}
        <path d={weg(n.mond)} class="mond" />
        <path d={weg(n.ziel)} class="ziel" />
        <path d="M{jetzt} 0V{H}" class="jetzt" /><circle cx={jetzt} cy={y(hoehe)} r="4" />
      {/if}
    </g>
    {#each [3, 6, 9, 12, 15, 18, 21] as s (s)}<text x={(s / 24) * B} y="128">{uhrzeit(h.mittag + s * 3_600_000).slice(0, 2)}</text>{/each}
  </svg>
  <div class="reihe legende"><span><i class="strich ziel"></i>{h.ziel?.name}</span>{#if h.ziel?.id !== "Mond"}<span><i class="strich mond"></i>Mond</span>{/if}{#if wolken.length}<span><i class="strich wolken"></i>Wolken</span>{/if}</div>
</div>
