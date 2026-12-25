<script lang="ts">
  // Zum offenen Artikel: Bild des Objekts wählen, anderen Artikel zuordnen, Gespeichertes entfernen
  import { groesse } from "../lib/format";
  import { wissensadresse } from "../lib/huelle";
  import { w } from "../lib/wissen.svelte";
  import { z } from "../lib/zustand.svelte";
  import Halten from "./Halten.svelte";

  const name = (pfad: string) => pfad.split("/").at(-1)!;
  const bilder = $derived((w.stand?.bilder ?? []).map(name));
  const gewaehlt = $derived.by(() => {
    const b = w.schluessel === null ? undefined : z.einstellungen.bilder[w.schluessel];
    return b && bilder.includes(b) ? b : bilder[0];
  });
  const eintrag = $derived(w.gespeichert.find((e) => e.schluessel === w.schluessel));
  const verweis = $derived(w.schluessel === null ? undefined : z.einstellungen.verweise[w.schluessel]);

  let adresse = $state("");
  let titel = $state("");
  let holt = $state(false);
  $effect(() => {
    titel = verweis ?? "";
  });
  async function bildHolen(e: SubmitEvent) {
    e.preventDefault();
    holt = true;
    if (await w.bildLaden(adresse)) adresse = "";
    holt = false;
  }
  function zuordnen(e: SubmitEvent) {
    e.preventDefault();
    void w.verweisen(titel);
  }
</script>

{#if w.schluessel !== null}
      <b>Bild für Karte und Steckbrief</b>
      {#if bilder.length}
        <div class="bilder">
          {#each bilder as b (b)}
            <button aria-pressed={b === gewaehlt} title={b.startsWith("manuell.") ? "Eigenes Bild" : b} aria-label={b} onclick={() => w.bildWaehlen(b)}><img src={wissensadresse(w.schluessel, 240, b, w.bildstand)} alt="" loading="lazy" />{#if b === gewaehlt}<i class="fa-solid fa-check"></i>{/if}</button>
          {/each}
        </div>
      {:else}<p class="leise">Keine Bilder gespeichert</p>{/if}
      <form class="reihe" onsubmit={bildHolen}>
        <input class="feld" placeholder="https://... eigenes Bild" bind:value={adresse} spellcheck="false" />
        <button class="taste nur" title="Bild laden" aria-label="Bild laden" disabled={!adresse.trim() || holt}><i class={["fa-solid", holt ? "fa-spinner fa-spin" : "fa-download"]}></i></button>
      </form>

      <b class="trenner">Anderer Artikel</b>
      <form class="stapel" onsubmit={zuordnen}>
        <input class="feld" placeholder="Titel oder Adresse" bind:value={titel} spellcheck="false" />
        <div class="reihe umbrechen">
          <button class="taste dehnen" disabled={w.laedt || !titel.trim() || titel.trim() === verweis}>Zuordnen</button>
          <button class="taste dehnen" type="button" disabled={w.laedt || !verweis} onclick={() => w.verweisen("")}>Zurück zum eigenen</button>
        </div>
      </form>
    {#if eintrag}
      <div class="stapel trenner">
        <small class="leise umbruch waehlbar">{eintrag.ordner} ({groesse(eintrag.bytes)})</small>
        <Halten titel="Eine Sekunde halten: legt den Ordner in den Papierkorb" icon="trash" text="In den Papierkorb" sperre={w.laedt} fertig={() => w.entfernen(eintrag.schluessel)} />
      </div>
    {/if}
{/if}
