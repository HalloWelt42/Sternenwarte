# Sternenwarte

Aufnahmen vom Teleskop entwickeln, selbst stapeln und am Himmel wiederfinden.

![Der Himmel über Berlin dreht sich im Zeitraffer](docs/himmel.webp)

**Projektseite: https://hallowelt42.github.io/Sternenwarte/**

**Für Handy und iPad: https://hallowelt42.github.io/Sternenwarte/draussen/**

Alles Wichtige in gut zwei Minuten: [Sternenwarte im Video](https://www.youtube.com/watch?v=nPGN1N3jyWQ)

**[Für den Mac laden](https://github.com/HalloWelt42/Sternenwarte/releases/latest/download/Sternenwarte.dmg)** (Apple-Chip, ab macOS 13.3). Die App ist nicht bei Apple angemeldet. Beim ersten Start hilft
unter "Systemeinstellungen", "Datenschutz & Sicherheit" die Taste "Dennoch öffnen".

Sternenwarte ist eine Mac-App für die Bilder eines DWARF 3. Sie hat vier Bereiche:

- **Dunkelkammer**: Aufnahmen und Panoramen ansehen, strecken und mit der Tonwertkurve entwickeln, die Einzelbilder neu
  stapeln, mit dem Stapel des Teleskops vergleichen, als PNG, TIFF mit 16 Bit oder JPEG ausgeben.
- **Sternkompass**: Was steht wann wo am Himmel? Drei drehbare Kugeln zeigen Ziel, Sonne und Mond, dazu kommen eine Karte
  als Kuppel, Panorama oder 3D-Himmel, die Höhe über die ganze Nacht, Wolken aus der Wettervorhersage und eine Liste mit
  den lohnendsten Zielen der Nacht. Ein Zeitraffer spielt sie ab. Eigene Aufnahmen liegen an ihrer Stelle am Himmel.
- **Wissen**: Artikel der Wikipedia zu den Objekten, gespeichert neben den Aufnahmen und ohne Netz lesbar.
- **Draußen**: Für den Abend am Teleskop. Wohin die Drehachse für den EQ-Modus zeigen muss, in welcher Richtung und Höhe
  das Ziel steht, was gerade lohnt und welche hellen Sterne sich zum Anpeilen eignen. Auf Wunsch alles in Rot.

Den Bereich Draußen gibt es auch als Webseite für Handy und iPad. Der Himmel dreht sich dort mit dem Gerät, und an einem
hellen Stern oder am Mond lässt sich die Richtung nachstellen. Legt man das Gerät auf den gekippten Stativkopf, misst es
die Neigung. Vom Startbildschirm aus startet die Seite auch ohne Netz.

Die Originale des Teleskops ändert die App nie. Der Import kopiert, und was sie selbst ablegt, sind Artikel im Ordner
`wiki` des Arbeitsordners und ihre Einstellungen.

Ins Netz geht die App nur für Artikel und Wetter. Der Wetterdienst bekommt den Standort auf etwa einen Kilometer gerundet.

![Sternkompass mit Orionnebel](oberflaeche/seite/public/bilder/sternkompass.webp)

![Eigener Stapel neben dem Stapel des Teleskops](oberflaeche/seite/public/bilder/stapeln.webp)

![Artikel zum Orionnebel](oberflaeche/seite/public/bilder/wissen.webp)

![Bereich Draußen im Rotlicht](oberflaeche/seite/public/bilder/draussen.webp)

## Bauen

Nötig sind ein Mac mit Apple Silicon, die Xcode-Werkzeuge, Rust und Node.

```bash
npm --prefix oberflaeche ci
```

```bash
bash tools/installieren.sh
```

Das zweite Skript baut die App und legt sie in den Ordner Programme. Wer eine eigene Signatur im Schlüsselbund hat, nennt
sie mit `git config sternenwarte.signatur "Name"`. `bash tools/paket.sh <Ordner>` packt die App zum Weitergeben.

Die Projektseite holt ihren Himmel aus dem Kern, die Seite Draußen bringt den Kern als WebAssembly mit. Dafür braucht Rust
einmal `rustup target add wasm32-unknown-unknown`.

```bash
cargo run -p sternenwarte-kern --example seite -- oberflaeche/seite/daten && bash tools/browserkern.sh && npm --prefix oberflaeche run seite
```

## Aufbau

| Ordner | Inhalt |
|---|---|
| `kern/` | Alles Rechnen in Rust: Bilder lesen, stapeln, entwickeln, Himmel, Artikel. Kennt weder Fenster noch Netz. |
| `browser/` | Der Himmel des Kerns als WebAssembly für die Seite Draußen |
| `app/src-tauri/` | Die Hülle: Fenster, Menü, Einstellungen, Netz, Bilder für die Oberfläche |
| `oberflaeche/` | Die Oberfläche in Svelte |
| `oberflaeche/seite/` | Die Projektseite und die Seite Draußen, beide mit der Sternkarte der App |
| `app/pruefung/` | Rundgänge durch die echte App |

Die Typen zwischen Rust und Oberfläche entstehen beim Testen des Kerns und der Hülle in `oberflaeche/src/vertrag`.

## Prüfen

```bash
cargo test --workspace --features sternenwarte-kern/vertrag
```

```bash
npm --prefix oberflaeche run pruefen && npm --prefix oberflaeche test
```

Die Rundgänge bedienen die echte App mit Maus und Menü. Sie brauchen einen Bau mit dem Merkmal `pruefstand` und
Probematerial: einen Ordner mit `bilder` (ein Arbeitsordner) und `Teleskop` (eine Quelle für den Import). Gearbeitet wird
immer auf einer Kopie.

```bash
npm --prefix oberflaeche run build && cargo build -p sternenwarte-app --features pruefstand,tauri/custom-protocol
```

```bash
STERNENWARTE_PROBE=/Pfad/zum/Probematerial node app/pruefung/dunkelkammer.mjs
```

Ebenso `sternkompass.mjs`, `wissen.mjs`, `draussen.mjs` und `ordner.mjs`.

## Lizenz

Nicht-kommerzielle Lizenz v2.0 (`LicenseRef-Sternenwarte-NC-2.0`), basierend auf
[CC BY-NC-ND 4.0](https://creativecommons.org/licenses/by-nc-nd/4.0/legalcode.de) mit Ergänzungen. Copyright 2026
HalloWelt42. Vollständig in [`LICENSE`](LICENSE). Bilder, Sterndaten und Drittsoftware stehen mit ihren Lizenzen in
[`NOTICE.md`](NOTICE.md).

## Unterstützung

Wer die Weiterentwicklung unterstützen möchte, findet hier den Weg: https://hallowelt42.github.io/spenden/
