<script lang="ts">
  // Zwei Fassungen desselben Bildes übereinander, die Trennung lässt sich ziehen
  let { links, rechts, vorher, nachher, breite, hoehe }: { links: string; rechts: string; vorher: string; nachher: string; breite: number; hoehe: number } = $props();
  let teiler = $state(38);
</script>

<div class="vergleich" style:--teiler="{teiler}%">
  <img src={rechts} alt={nachher} width={breite} height={hoehe} loading="lazy" />
  <img class="oben" src={links} alt={vorher} width={breite} height={hoehe} loading="lazy" />
  <span class="schild">{vorher}</span><span class="schild rechts">{nachher}</span>
  <div class="strich"><i class="fa-solid fa-left-right"></i></div>
  <input type="range" min="0" max="100" step="0.1" bind:value={teiler} aria-label="Trennung zwischen {vorher} und {nachher}" />
</div>
