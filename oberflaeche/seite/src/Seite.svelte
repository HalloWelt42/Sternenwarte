<script lang="ts">
  import { FILM, LADEN, REPO, VERSION } from "./angaben";
  import Himmelsflaeche from "./Himmelsflaeche.svelte";
  import Vergleich from "./Vergleich.svelte";

  // YouTube wird erst gefragt, wenn jemand den Film sehen will
  let filmLaeuft = $state(false);
  function filmZeigen(e: MouseEvent) {
    if (e.metaKey || e.ctrlKey || e.shiftKey) return;
    e.preventDefault();
    filmLaeuft = true;
  }
</script>

{#snippet bild(name: string, alt: string)}
  <img class="fenster" src="./bilder/{name}.webp" {alt} width="2880" height="1800" loading="lazy" />
{/snippet}

<header class="kopfbild">
  <Himmelsflaeche />
  <div class="kopfzeile"><seiten-teilen></seiten-teilen></div>
  <div class="ansage">
    <img src="./symbol.png" alt="" width="72" height="72" />
    <h1>Sternenwarte</h1>
    <p>Sieh nach, was heute Nacht am Himmel steht. Finde dein Ziel und mach aus den Aufnahmen deines Teleskops fertige Bilder.</p>
    <div class="tasten">
      <a class="taste haupt" href={LADEN}><i class="fa-solid fa-download"></i>Für den Mac laden</a>
      <a class="taste" href="./draussen/"><i class="fa-solid fa-mobile-screen"></i>Auf Handy und iPad</a>
      <a class="taste" href={REPO}><i class="fa-brands fa-github"></i>Quelltext</a>
    </div>
    <small>Kostenlos, für Macs mit Apple-Chip ab macOS 13.3</small>
  </div>
</header>

<main>
  {#if FILM}
    <section>
      {#if filmLaeuft}
        <iframe
          class="fenster film" src="https://www.youtube-nocookie.com/embed/{FILM}?autoplay=1&hl=de" title="Sternenwarte im Video"
          allow="autoplay; encrypted-media; fullscreen; picture-in-picture" referrerpolicy="strict-origin-when-cross-origin"
        ></iframe>
      {:else}
        <a class="film" href="https://www.youtube.com/watch?v={FILM}" target="_blank" rel="noopener" onclick={filmZeigen}>
          <img class="fenster" src="./bilder/film.webp" alt="Sternenwarte im Video" width="1280" height="720" />
          <span class="taste haupt"><i class="fa-solid fa-play"></i>Video ansehen</span>
        </a>
      {/if}
    </section>
  {/if}

  <section>
    <div class="text">
      <h2>Der ganze Himmel für deinen Ort</h2>
      <p>188 Ziele und 90.000 Sterne, als Kuppel, Panorama oder räumlicher Blick. Für jedes Ziel siehst du die Höhe über die ganze Nacht, dazu Mond, Wolken und die beste Stunde.</p>
      <p>Die drei durchsichtigen Kugeln zeigen, wo Ziel, Sonne und Mond gerade stehen und welchen Weg sie nehmen. Im Zeitraffer läuft alles zusammen.</p>
    </div>
    {@render bild("sternkompass", "Sternkarte mit Orionnebel, Höhenkurve und den drei Kugeln")}
  </section>

  <section>
    <div class="text">
      <h2>Deine Aufnahmen am Himmel</h2>
      <p>Jede Aufnahme liegt genau dort, wohin das Teleskop gezeigt hat, in echter Größe und richtig gedreht. So siehst du sofort, was noch ins Bild gepasst hätte.</p>
    </div>
    {@render bild("aufnahme", "Eigene Aufnahme der Andromedagalaxie an ihrer Stelle in der Sternkarte")}
  </section>

  <section>
    <div class="text">
      <h2>Aus dunklen Rohdaten wird ein Bild</h2>
      <p>Fünf Stile geben den Anfang vor, dann folgen Tonwertkurve, Farbe und Weißabgleich. Die Originale bleiben immer, wie sie sind. Fertige Bilder gibt es als PNG, JPEG oder TIFF mit 16 Bit.</p>
    </div>
    <Vergleich links="./bilder/m31-roh.webp" rechts="./bilder/m31-fertig.webp" vorher="Rohbild" nachher="Entwickelt" breite={2160} hoehe={1200} />
  </section>

  <section>
    <div class="text">
      <h2>Selbst stapeln</h2>
      <p>Die App richtet die Einzelbilder nach den Sternen aus, zieht das Dunkelbild ab, gleicht den Lichtabfall am Rand aus und wirft Satelliten und heiße Pixel hinaus. Das Ergebnis steht direkt neben dem Stapel des Teleskops.</p>
    </div>
    {@render bild("stapeln", "Eigener Stapel neben dem Stapel des Teleskops")}
  </section>

  <section>
    <div class="text">
      <h2>Zu jedem Ziel der Artikel</h2>
      <p>Die App holt den Artikel aus der Wikipedia und legt ihn neben deine Aufnahmen. Danach liest du ihn auch ohne Netz.</p>
    </div>
    {@render bild("wissen", "Artikel zum Orionnebel")}
  </section>

  <section>
    <div class="text">
      <h2>Draußen am Teleskop</h2>
      <p>Große Zahlen sagen dir, in welche Richtung und wie hoch du zielen musst. Dazu kommen Himmelspol und Kippwinkel für die parallaktische Aufstellung und helle Sterne zum Anpeilen. Im Rotlicht bleiben deine Augen an die Dunkelheit gewöhnt.</p>
    </div>
    {@render bild("draussen", "Bereich Draußen im Rotlicht")}
  </section>

  <section>
    <div class="text">
      <h2>Auf Handy und iPad dabei</h2>
      <p>Halte das Gerät an den Himmel, und die Karte dreht sich mit. Ein Pfeil führt dich zum Ziel, und an einem hellen Stern oder am Mond stellst du die Richtung genau ein. Liegt das Gerät auf dem gekippten Stativkopf, misst es die Neigung.</p>
      <p>Lege die Seite auf den Startbildschirm, dann startet sie wie eine App und läuft auch ohne Netz.</p>
      <a class="taste haupt" href="./draussen/"><i class="fa-solid fa-mobile-screen"></i>Draußen öffnen</a>
    </div>
    <div class="geraete">
      <img class="fenster" src="./bilder/handy.webp" alt="Karte auf dem Handy, sie folgt dem Gerät" width="780" height="1688" loading="lazy" />
      <img class="fenster" src="./bilder/ipad.webp" alt="Karte, Ziele und Ausrichten auf dem iPad" width="2360" height="1640" loading="lazy" />
    </div>
  </section>

  <section class="laden">
    <h2>Laden und loslegen</h2>
    <ol>
      <li><a href={LADEN}>Sternenwarte.dmg</a> laden (Version {VERSION}) und die App in den Ordner Programme ziehen.</li>
      <li>Beim ersten Start fragt macOS nach, weil die App nicht bei Apple angemeldet ist. Unter "Systemeinstellungen", "Datenschutz &amp; Sicherheit" gibt es dafür die Taste "Dennoch öffnen".</li>
      <li>Ordner mit deinen Aufnahmen wählen oder direkt vom angeschlossenen DWARF 3 importieren. Der Sternkompass geht auch ganz ohne Teleskop.</li>
    </ol>
    <p>Alles bleibt auf deinem Mac. Ins Netz geht die App nur für Artikel und Wetter, und der Wetterdienst bekommt deinen Standort nur auf etwa einen Kilometer genau.</p>
  </section>

  <section class="quellen">
    <h2>Quellen</h2>
    <p>
      Sterne aus dem <a href="https://www.astronexus.com/projects/hyg">HYG-Verzeichnis</a> von David Nash (CC BY-SA).
      <a href="https://commons.wikimedia.org/wiki/File:FullMoon2010.jpg">Mondfoto</a> von Gregory H. Revera (CC BY-SA 3.0), freigestellt.
      <a href="https://commons.wikimedia.org/wiki/File:Orion_Nebula_-_Hubble_2006_mosaic_18000.jpg">Orionnebel</a> von NASA, ESA, M. Robberto (STScI/ESA) und dem Hubble Orion Treasury Project Team.
      <a href="https://commons.wikimedia.org/wiki/File:M31_andromeda_galaxy_2026-11-05_153x120s_f.jpg">Andromedagalaxie im Steckbrief</a> von Bortle7 (CC BY-SA 4.0).
      <a href="https://commons.wikimedia.org/wiki/File:Plejaden-new.tif">Plejaden</a> von Bwkurl (CC BY 4.0).
      Artikel aus der <a href="https://de.wikipedia.org">Wikipedia</a> (CC BY-SA 4.0). Wetter vom Deutschen Wetterdienst über <a href="https://brightsky.dev">Bright Sky</a>; auf den Bildern ist es ein Beispiel.
      Die Teleskopaufnahmen sind von HalloWelt42.
      <a href="{REPO}/blob/main/NOTICE.md">Alle Lizenzen</a>
    </p>
  </section>
</main>

<footer><seiten-fuss></seiten-fuss></footer>
