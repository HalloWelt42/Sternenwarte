# Bilder, Daten und Drittsoftware

Sternenwarte selbst steht unter der nicht-kommerziellen Lizenz v2.0 (`LicenseRef-Sternenwarte-NC-2.0`, siehe `LICENSE`).
Was unten steht, behält seine eigene Lizenz.

## Bilder und Daten

| Was | Urheber und Lizenz | Quelle |
|---|---|---|
| Mondfoto "Full Moon" (FullMoon2010.jpg), rund freigestellt und verkleinert | Gregory H. Revera, CC BY-SA 3.0 | https://commons.wikimedia.org/wiki/File:FullMoon2010.jpg |
| Sterne (`kern/daten/sterne.bin`), Auswahl aus dem HYG-Verzeichnis | David Nash, CC BY-SA | https://www.astronexus.com/projects/hyg |

| Orionnebel in den Bildschirmfotos | NASA, ESA, M. Robberto (Space Telescope Science Institute/ESA) und das Hubble Space Telescope Orion Treasury Project Team, gemeinfrei | https://commons.wikimedia.org/wiki/File:Orion_Nebula_-_Hubble_2006_mosaic_18000.jpg |
| Andromedagalaxie im Steckbrief der Bildschirmfotos | Bortle7, CC BY-SA 4.0 | https://commons.wikimedia.org/wiki/File:M31_andromeda_galaxy_2026-11-05_153x120s_f.jpg |
| Plejaden in den Bildschirmfotos | Bwkurl, CC BY 4.0 | https://commons.wikimedia.org/wiki/File:Plejaden-new.tif |
| Artikeltext in den Bildschirmfotos | Autoren der Wikipedia, CC BY-SA 4.0 | https://de.wikipedia.org/wiki/Orionnebel |

Die Teleskopaufnahmen in den Bildschirmfotos sind von HalloWelt42.

Die Bearbeitung des Mondfotos und die Auswahl der Sterne stehen unter derselben Lizenz wie ihre Vorlagen.

Artikel und Bilder der Wikipedia lädt die App erst beim Benutzen. Die Texte stehen unter CC BY-SA 4.0, für die Bilder gilt,
was auf ihrer Seite steht. Jeder Artikel nennt seine Adresse. Wetterdaten kommen vom Deutschen Wetterdienst über
https://brightsky.dev.

## App und Kern (Rust)

| Baustein | Lizenz | Quelle |
|---|---|---|
| Tauri mit wry, tao und dem Baustein für Dateifenster | MIT oder Apache-2.0, tao: Apache-2.0 | https://tauri.app |
| image, tiff, half, rayon | MIT oder Apache-2.0 | https://crates.io |
| serde, serde_json, thiserror, tempfile, unicode-normalization | MIT oder Apache-2.0 | https://crates.io |
| ureq mit rustls | MIT oder Apache-2.0, rustls auch ISC | https://github.com/algesten/ureq |
| ts-rs, nur beim Bauen | MIT | https://github.com/Aleph-Alpha/ts-rs |

Mit Tauri kommen weitere Bausteine; die genauen Fassungen stehen in `Cargo.lock`.

## Oberfläche

| Baustein | Lizenz | Quelle |
|---|---|---|
| Svelte, Vite | MIT | https://svelte.dev, https://vite.dev |
| Schrift Barlow | OFL-1.1 | https://github.com/jpt/barlow |
| Font Awesome Free | Symbole CC BY 4.0, Schrift OFL-1.1, Code MIT | https://fontawesome.com |
