<script lang="ts">
  // Wo du stehst, womit du schaust und was die Karte zeigt
  import { standort } from "../../../src/lib/format";
  import { h } from "../../../src/lib/himmel.svelte";
  import { melden } from "../../../src/lib/meldungen.svelte";
  import { einstellen, z } from "../../../src/lib/zustand.svelte";
  import { REPO } from "../angaben";

  const e = $derived(z.einstellungen);
  let sucht = $state(false);
  // Auf drei Stellen, das sind rund hundert Meter; genauer braucht es der Himmel nicht
  const kurz = (w: number) => Math.round(w * 1000) / 1000;

  function finden() {
    sucht = true;
    navigator.geolocation.getCurrentPosition(
      ({ coords }) => {
        sucht = false;
        einstellen({ ort: { breite: kurz(coords.latitude), laenge: kurz(coords.longitude) } });
      },
      (grund) => {
        sucht = false;
        melden(grund.code === grund.PERMISSION_DENIED ? "Der Browser gibt den Standort nicht frei. Trage ihn unten von Hand ein." : "Der Standort ließ sich nicht bestimmen. Trage ihn unten von Hand ein.");
      },
      { timeout: 20_000, maximumAge: 600_000 },
    );
  }
  function setzen(was: "breite" | "laenge", feld: HTMLInputElement) {
    const [wert, grenze] = [Number(feld.value.replace(",", ".")), was === "breite" ? 90 : 180];
    if (feld.value.trim() !== "" && Math.abs(wert) <= grenze) einstellen({ ort: { ...e.ort, [was]: kurz(wert) } });
    feld.value = text(e.ort[was]);
  }
  const text = (w: number) => String(w).replace(".", ",");
</script>

<section class="polster stapel">
  <h1 class="gross">Standort</h1>
  <p class="zahl">{standort(e.ort.breite, e.ort.laenge)}</p>
  <button class="taste" disabled={sucht} onclick={finden}><i class="fa-solid fa-location-crosshairs"></i>{sucht ? "Sucht" : "Standort des Geräts nehmen"}</button>
  <div class="angaben">
    <label for="breite">Breite</label>
    <input id="breite" class="feld zahl" inputmode="text" autocomplete="off" value={text(e.ort.breite)} onchange={(x) => setzen("breite", x.currentTarget)} />
    <label for="laenge">Länge</label>
    <input id="laenge" class="feld zahl" inputmode="text" autocomplete="off" value={text(e.ort.laenge)} onchange={(x) => setzen("laenge", x.currentTarget)} />
    <label for="teleskop">Teleskop</label>
    <select id="teleskop" class="feld" value={e.instrument.name} onchange={(x) => h.instrument(z.fest.instrumente[x.currentTarget.selectedIndex]!)}>
      {#each z.fest.instrumente as i (i.name)}<option>{i.name}</option>{/each}
    </select>
  </div>
  <label class="ankreuzen"><input type="checkbox" checked={e.sternbilder} onchange={(x) => einstellen({ sternbilder: x.currentTarget.checked })} />Sternbilder</label>
  <label class="ankreuzen"><input type="checkbox" checked={e.gitter} onchange={(x) => einstellen({ gitter: x.currentTarget.checked })} />Gitter</label>
  <p class="leise">Der Standort bleibt auf deinem Gerät. Nur der Wetterdienst bekommt ihn, auf etwa einen Kilometer gerundet.</p>
  <p class="leise">
    <a href="../">Sternenwarte für den Mac</a>. Sterne aus dem HYG-Verzeichnis (CC BY-SA), Wetter vom Deutschen Wetterdienst über Bright Sky,
    <a href="{REPO}/blob/main/NOTICE.md">alle Lizenzen</a>.
  </p>
  <seiten-fuss></seiten-fuss>
</section>
