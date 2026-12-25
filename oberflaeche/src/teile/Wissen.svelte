<script lang="ts">
  import { datum, groesse, zahl } from "../lib/format";
  import { versuchen } from "../lib/huelle";
  import { ONLINE_AB, w } from "../lib/wissen.svelte";
  import { abbrechen, z } from "../lib/zustand.svelte";
  import Artikeltext from "./Artikeltext.svelte";
  import Artikelspalte from "./Artikelspalte.svelte";

  let text = $state<HTMLElement>();
  const a = $derived(w.stand?.artikel);
  // Ein neuer Artikel fängt oben an
  $effect(() => {
    void w.schluessel;
    text?.scrollTo(0, 0);
  });
  const zeilen = $derived(w.gespeichert.filter((e) => e.titel.toLocaleLowerCase("de").includes(w.suche.trim().toLocaleLowerCase("de"))));
</script>

<div class={["bereich", { schmal: !z.einstellungen.seitenleiste }]}>
  <aside class="spalte links">
    <div class="tabs voll" role="tablist">
      <button role="tab" aria-selected={w.liste === "titel"} onclick={() => (w.liste = "titel")}>Themen</button>
      <button role="tab" aria-selected={w.liste === "gespeichert"} onclick={() => (w.liste = "gespeichert")}>Gespeichert</button>
    </div>
    <div class="polster"><input class="feld" type="search" placeholder="Suchen" value={w.suche} oninput={(e) => w.suchen(e.currentTarget.value)} spellcheck="false" /></div>
    <div class="rollt">
      {#if w.liste === "titel"}
        {#each w.hier as t (t)}
          <button class="objekt einzeilig" aria-current={w.schluessel === t} onclick={() => w.oeffnen(t)}>
            <span class="kurz">{t}</span>{#if w.vorhanden.has(t)}<i class="fa-solid fa-circle-check leise" title="Gespeichert"></i>{/if}
          </button>
        {/each}
        {#if w.suche.trim().length >= ONLINE_AB}
          <h2 class="abschnitt">Aus der Wikipedia</h2>
          {#each w.dazu as t (t)}
            <button class="objekt einzeilig" aria-current={w.schluessel === t} onclick={() => w.oeffnen(t)}><span class="kurz">{t}</span></button>
          {:else}<p class="polster leise ohne-oben">{w.onlinefehler ?? (w.onlinesucht ? "Sucht" : "Nichts weiter gefunden")}</p>{/each}
        {/if}
      {:else}
        {#each zeilen as e (e.ordner)}
          <button class="objekt" aria-current={w.schluessel === e.schluessel} onclick={() => w.oeffnen(e.schluessel)}>
            <b class="kurz">{e.titel}</b><span class="zahl leise">{groesse(e.bytes)}</span>
            <small class="kurz zahl">{datum(e.geholt)}</small><small class="zahl">{e.bilder} {e.bilder === 1 ? "Bild" : "Bilder"}</small>
          </button>
        {/each}
      {/if}
    </div>
    <div class="fuss reihe">
      {#if w.liste === "titel"}
        <span class="dehnen zahl leise kurz">{zahl(w.titel.length)} Themen</span>
        {#if z.vorgaenge.titel}<button class="taste" onclick={() => abbrechen("titel")}><i class="fa-solid fa-spinner fa-spin"></i>Abbrechen</button>
        {:else}<button class="taste" title="Weitere Themen aus den Kategorien der Wikipedia" onclick={() => w.titelNachladen()}><i class="fa-solid fa-plus"></i>Mehr Themen</button>{/if}
      {:else}
        <span class="dehnen zahl leise kurz">{w.gespeichert.length} Artikel, {groesse(w.belegt)}</span>
        <button class="taste" title="Artikel zu allen Objekten laden" onclick={() => (z.blatt = "sammeln")}>
          <i class="fa-solid fa-download"></i>{z.vorgaenge.sammeln ? `${Math.round(z.vorgaenge.sammeln.anteil * 100)} %` : "Alle laden"}
        </button>
      {/if}
    </div>
  </aside>

  <main class="mitte">
    {#if w.schluessel !== null}
      <div class="leiste">
        <h1 class="dehnen kurz">{a?.titel ?? w.schluessel}</h1>
        {#if w.laedt}<span class="leise"><i class="fa-solid fa-spinner fa-spin"></i> Lädt</span>
        {:else if a}<span class="leise zahl">Stand {datum(a.geholt)}</span>{/if}
        <button class="taste nur flach" title="Neu laden" aria-label="Neu laden" disabled={w.laedt} onclick={() => w.holen()}><i class="fa-solid fa-rotate"></i></button>
        <button class="taste nur flach" title="Im Browser öffnen" aria-label="Im Browser öffnen" disabled={!a} onclick={() => versuchen("im_browser", { adresse: a!.adresse })}><i class="fa-solid fa-arrow-up-right-from-square"></i></button>
      </div>
      {#if w.fehler}<p class="streifen"><i class="fa-solid fa-triangle-exclamation mittel"></i>{a ? `Auffrischen ging nicht: ${w.fehler}. Hier steht die gespeicherte Fassung.` : `Der Artikel ließ sich nicht laden: ${w.fehler}`}</p>{/if}
      <article class="rollt artikel" bind:this={text}>
        {#if a}
          <Artikeltext artikel={a} />
        {:else if !w.laedt}
          <button class="taste" onclick={() => w.holen()}><i class="fa-solid fa-download"></i>Artikel laden</button>
        {/if}
      </article>
    {:else}
      <div class="leer"><i class="fa-solid fa-book-open"></i><p>Kein Thema gewählt</p></div>
    {/if}
  </main>

  <Artikelspalte />
</div>
