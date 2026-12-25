<script lang="ts">
  import { d } from "../lib/dunkelkammer.svelte";
  import { beginn, dauer, deklination, rektaszension } from "../lib/format";
  import { kompassAuf, wissenAuf } from "../lib/tun.svelte";
  import { MOND, SONNE } from "../lib/himmel.svelte";
  import Notiz from "./Notiz.svelte";
  import Taste from "./Taste.svelte";

  const a = $derived(d.zeile?.aufnahme);
  const o = $derived(d.zeile?.objekt ?? (d.titel === "Mond" ? MOND : d.titel === "Sonne" ? SONNE : null));
  const zeilen = $derived.by<[string, string | number | null | undefined][]>(() => {
    const p = d.panorama;
    if (p) return [["Aufbau", `${p.zeilen} x ${p.spalten}`], ["Kacheln", p.kacheln], ["Beginn", beginn(p.beginn)], ["Ordner", p.kennung]];
    if (!a) return [];
    return [
      ["Beginn", beginn(a.beginn)],
      ["Kamera", a.kamera === "WIDE" ? "Weitwinkel" : "Tele"],
      ["Einzelbilder", a.bilder],
      ["Belichtung", `${a.belichtung.replace(".", ",")} s`],
      ["Insgesamt", (a.sekunden ?? 0) * a.bilder < 1 ? null : dauer(a.sekunden! * a.bilder)],
      ["Gain", a.gain],
      ["Filter", a.filter],
      ["Temperatur", a.temperatur === null ? null : `${a.temperatur} °C`],
      ["Binning", a.binning],
      ["Format", a.format],
      ["Vom Gerät gestapelt", a.gestapelt === null ? null : a.geplant === null ? a.gestapelt : `${a.gestapelt} von ${a.geplant}`],
      ["Rektaszension", a.ra === null ? null : rektaszension(a.ra)],
      ["Deklination", a.dec === null ? null : deklination(a.dec)],
      ["Ordner", a.kennung],
    ];
  });
</script>

<div class="rollt polster stapel">
  {#if o}
    <div>
      <div class="gross">{o.name}</div>
      <p class="leise">{o.namen.filter((n) => n !== o.name).join(", ")}</p>
    </div>
    <div class="reihe">
      <button class="taste dehnen" onclick={() => kompassAuf(o)}><i class="fa-solid fa-compass"></i>Am Himmel</button>
      <button class="taste dehnen" disabled={!o.artikel} onclick={() => wissenAuf(o.artikel!)}><i class="fa-solid fa-book-open"></i>Artikel</button>
    </div>
  {/if}
  <dl class="werte zahl">
    {#each zeilen as [name, wert] (name)}
      {#if wert !== null && wert !== undefined && wert !== ""}<dt>{name}</dt><dd>{wert}</dd>{/if}
    {/each}
  </dl>
  {#if o}<Notiz objekt={o.id} />{/if}
</div>
<div class="fuss"><Taste tat="im_finder" icon="folder-open" text="Im Finder zeigen" art="breit" /></div>
