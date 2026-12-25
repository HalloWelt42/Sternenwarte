// Lädt ein paar Artikel aus der Wikipedia, je einen alle fünf Sekunden.
import { createServer } from "node:http";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { bis, rundgang, warten } from "./probe.mjs";

await rundgang(async (a) => {
  const wiki = join(a.bilder, "wiki");
  const suche = (t) => a.eingeben(".links input[type=search]", t);
  const titel = () => a.inhalt(".mitte .leiste h1");
  await a.menue("wissen");
  await a.erwarte("Themenliste", ".links .fuss", /\d+ Themen/);
  await a.klickText(".links [role=tab]", "Gespeichert");
  await a.erwarte("Gespeicherte Artikel mit Größe", ".links .fuss", /1\d\d Artikel, /);
  await a.js('document.querySelector(".links .objekt").click(); 1');
  await bis("Artikel mit Bildern", async () => (await a.zahl(".artikel img")) > 0, 8000).catch(() => {});
  a.punkt("Gespeicherter Artikel mit Bildern", (await a.zahl(".artikel img")) > 0, await titel());
  await warten(500);
  await a.foto("artikel");

  // Bild wählen und eigenes Bild
  const bilder = await a.zahl(".bilder button");
  await a.js('document.querySelector(".bilder button:last-child").click(); 1');
  await warten(500);
  a.punkt("Anderes Bild gewählt und gemerkt", Object.keys(a.einstellungen().bilder).length === 1, a.einstellungen().bilder);
  const bild = readFileSync(join(import.meta.dirname, "../src-tauri/icons/128x128.png"));
  const dienst = createServer((frage, antwort) => (frage.url === "/bild.png" ? antwort.setHeader("content-type", "image/png").end(bild) : antwort.writeHead(404).end())).listen(0, "127.0.0.1");
  await bis("Bilddienst", () => dienst.address());
  const adresse = `http://127.0.0.1:${dienst.address().port}`;
  const bildHolen = async (weg) => {
    await a.eingeben('input[placeholder^="https"]', adresse + weg);
    await warten(100);
    await a.klick('[aria-label="Bild laden"]');
  };
  await bildHolen("/bild.png");
  await bis("eigenes Bild", async () => (await a.zahl(".bilder button")) > bilder).catch(() => {});
  a.punkt("Eigenes Bild per Adresse", (await a.zahl(".bilder button")) === bilder + 1);
  await bildHolen("/fehlt.png");
  await a.erwarte("Fehlendes Bild gibt eine Meldung", ".meldung", /nicht gefunden/);
  dienst.close();

  // Online suchen, laden, zuordnen, zurück
  await a.klickText(".links [role=tab]", "Themen");
  await suche("Kugelsternhaufen Omega");
  await a.erwarte("Suche in der Wikipedia", ".links .rollt", /Aus der Wikipedia[\s\S]*Omega/, 15_000);
  await suche("Barnards Pfeilstern");
  await a.erwarte("Treffer zum Laden", ".links .rollt", /Aus der Wikipedia\s+Barnards/, 15_000);
  await a.js('[...document.querySelectorAll(".links h2 ~ .objekt")][0].click(); 1');
  await warten(500);
  if (await a.js('!!document.querySelector(".artikel > button")')) await a.klick(".artikel > button");
  await bis("Artikel geladen", async () => /Barnard/.test(await titel()) && (await a.js('document.querySelector(".artikel").innerText.length > 300')), 40_000).catch(() => {});
  a.punkt("Fehlender Artikel geladen und abgelegt", /Barnard/.test(await titel()) && readdirSync(wiki).some((o) => o.startsWith("barnard")), await titel());
  const frei = () => bis("fertig geladen", () => a.js('!document.querySelector(".mitte .fa-spin")'), 40_000);
  await frei();
  const eigener = await titel();
  await a.eingeben('input[placeholder="Titel oder Adresse"]', "https://de.wikipedia.org/wiki/Dunkelwolke");
  await warten(100);
  await a.klickText(".rechts button", "Zuordnen");
  await bis("anderer Artikel", async () => (await titel()) !== eigener, 40_000).catch(() => {});
  a.punkt("Anderer Artikel zugeordnet", (await titel()) === "Dunkelwolke", await titel());
  await frei();
  await a.klickText(".rechts button", "Zurück zum eigenen");
  await bis("eigener Artikel", async () => (await titel()) === eigener, 40_000).catch(() => {});
  a.punkt("Zurück zum eigenen Artikel", (await titel()) === eigener && Object.keys(a.einstellungen().verweise).length === 0, await titel());

  // Kurz gehalten geschieht nichts
  const ordner = readdirSync(wiki).length;
  await bis("Taste zum Entfernen", () => a.js('!!document.querySelector(".halten:not(:disabled)")'));
  await a.js('document.querySelector(".halten").scrollIntoView(); 1');
  const t = await a.mitte(".halten");
  await a.griff("druecken", t);
  await warten(400);
  await a.griff("loslassen", t);
  await warten(900);
  a.punkt("Kurz halten entfernt nichts", readdirSync(wiki).length === ordner, `${ordner} auf ${readdirSync(wiki).length}`);

  // Mehr Themen und alle laden, jeweils mit Abbruch
  await suche("");
  await a.klickText(".links .fuss button", "Mehr Themen");
  await bis("Nachladen läuft", () => a.js('document.querySelector(".links .fuss").innerText.includes("Abbrechen")')).catch(() => {});
  await warten(3000);
  await a.klickText(".links .fuss button", "Abbrechen");
  await a.erwarte("Themen nachladen und abbrechen", ".links .fuss", /Mehr Themen/, 15_000);
  await a.klickText(".links [role=tab]", "Gespeichert");
  await a.klickText(".links .fuss button", "Alle laden");
  await warten(300);
  await a.foto("sammeln");
  await a.eingeben(".blatt select", "20", "change");
  await a.klickText(".blatt .fuss button", "Laden");
  await warten(7000);
  await a.klickText(".blatt .fortschritt button", "Abbrechen");
  await a.erwarte("Sammeln abgebrochen, Bericht mit Verlauf", ".blatt", /Abgebrochen[\s\S]*Geladen\s+\d+[\s\S]*Verlauf/, 20_000);
  await a.foto("bericht");
  a.punkt("Jeder Ordner hat einen Artikel oder Bilder", readdirSync(wiki).filter((o) => !o.startsWith(".")).every((o) => existsSync(join(wiki, o)) && readdirSync(join(wiki, o)).length > 0));
});
