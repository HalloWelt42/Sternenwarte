<script lang="ts">
  // Instrument und die Grenzen für Objekte, die dazu passen
  import { h } from "../lib/himmel.svelte";
  import { zahl } from "../lib/format";
  import { einstellen, z } from "../lib/zustand.svelte";
  import type { Objektfilter } from "../vertrag/Objektfilter";
  import Regler from "./Regler.svelte";

  const f = $derived(z.einstellungen.filter);
  const i = $derived(z.einstellungen.instrument);
  const arten = [...new Set(z.fest.objekte.filter((o) => o.groesse !== null).map((o) => o.art))].sort((a, b) => a.localeCompare(b, "de"));
  const setzen = (neu: Partial<Objektfilter>) => einstellen({ filter: { ...f, ...neu } });
  const art = (name: string, an: boolean) => setzen({ ohne: an ? f.ohne.filter((o) => o !== name) : [...f.ohne, name] });
  const eigenes = $derived(!z.fest.instrumente.some((v) => v.name === i.name));
  const gleich = $derived(JSON.stringify(f) === JSON.stringify(h.passend));
</script>

<div class="rollt polster stapel">
  <label class="stapel eng"><span>Instrument</span>
    <select class="feld" value={i.name} onchange={(x) => {
      const neu = z.fest.instrumente.find((v) => v.name === x.currentTarget.value);
      if (neu) h.instrument(neu);
    }}>
      {#each z.fest.instrumente as v (v.name)}<option>{v.name}</option>{/each}
      {#if eigenes}<option>{i.name}</option>{/if}
    </select>
  </label>
  {#if h.sichtfeld}
    <dl class="werte zahl">
      <dt>Sichtfeld</dt><dd>{zahl(h.sichtfeld.breite, 1)}° x {zahl(h.sichtfeld.hoehe, 1)}°</dd>
      <dt>Je Pixel</dt><dd>{zahl(h.sichtfeld.massstab, 2)}"</dd>
      <dt>Blende</dt><dd>f/{zahl(h.sichtfeld.blende, 1)}</dd>
    </dl>
  {/if}
  <div class="reihe trenner"><b class="dehnen">Passende Objekte</b><span class="zahl leise">{h.passende.length} von {h.katalog.length}</span></div>
  <label class="ankreuzen"><input type="checkbox" checked={f.alles} onchange={(x) => setzen({ alles: x.currentTarget.checked })} />Alles zeigen</label>
  <Regler name="Bis Helligkeit" wert={f.grenzhelligkeit} von={3} bis={20} schritt={0.5} stellen={1} einheit=" mag" sperre={f.alles} setzen={(grenzhelligkeit) => setzen({ grenzhelligkeit })} />
  <Regler name="Mindestens groß" wert={f.kleinste} von={0} bis={20} schritt={0.1} stellen={1} einheit="'" sperre={f.alles} setzen={(kleinste) => setzen({ kleinste })} />
  <Regler name="Höchstens groß" wert={f.groesste} von={10} bis={Math.max(600, f.groesste)} schritt={1} einheit="'" sperre={f.alles} setzen={(groesste) => setzen({ groesste })} />
  <label class="ankreuzen"><input type="checkbox" checked={f.sterne} disabled={f.alles} onchange={(x) => setzen({ sterne: x.currentTarget.checked })} />Einzelne Sterne</label>
  {#each arten as a (a)}
    <label class="ankreuzen"><input type="checkbox" checked={!f.ohne.includes(a)} disabled={f.alles} onchange={(x) => art(a, x.currentTarget.checked)} />{a}</label>
  {/each}
  <button class="taste" disabled={gleich || !h.passend} onclick={() => h.passend && setzen(h.passend)}><i class="fa-solid fa-arrow-rotate-left"></i>Passend zum Instrument</button>
</div>
