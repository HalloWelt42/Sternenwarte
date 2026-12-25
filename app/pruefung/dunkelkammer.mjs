import { existsSync, statSync } from "node:fs";
import { join } from "node:path";
import { bis, rundgang, warten } from "./probe.mjs";

const wert = (a, name) => a.js(`[...document.querySelectorAll(".regler")].find((r) => r.innerText.includes(${JSON.stringify(name)}))?.querySelector(".zahl").innerText`);
const reglerMitte = (a, name) => a.js(`(() => { const r = [...document.querySelectorAll(".regler")].find((r) => r.innerText.includes(${JSON.stringify(name)})).querySelector("input").getBoundingClientRect(); return { x: r.x + r.width * 0.75, y: r.y + r.height / 2 } })()`);

await rundgang(async (a) => {
  a.punkt("Aufnahmen und Panoramen in der Liste", (await a.zahl(".eintrag")) > 10, String(await a.zahl(".eintrag")));
  await a.klickText(".eintrag", "Andromedagalaxie");
  await bis("Bild steht", () => a.js('!!document.querySelector(".stile img")'));
  await warten(800);

  const vorher = await wert(a, "Hintergrund");
  await a.maus(await reglerMitte(a, "Hintergrund"));
  await warten(200);
  a.punkt("Regler folgt der Maus", vorher !== (await wert(a, "Hintergrund")), `${vorher} auf ${await wert(a, "Hintergrund")}`);
  await a.menue("entwicklung_zurueck");
  await warten(200);
  a.punkt("Zurücksetzen stellt die Vorgabe her", vorher === (await wert(a, "Hintergrund")));

  const punkte = await a.zahl(".kurve circle");
  const stelle = await a.mitte(".kurve", 40, 30);
  await a.maus(stelle, { x: stelle.x + 10, y: stelle.y - 25 });
  await warten(200);
  a.punkt("Kurve: Klicken setzt einen Punkt", (await a.zahl(".kurve circle")) === punkte + 1, `${punkte} auf ${await a.zahl(".kurve circle")}`);
  await a.foto("kurve");
  await a.js(`document.querySelector(".kurve").dispatchEvent(new MouseEvent("dblclick", { clientX: ${stelle.x + 10}, clientY: ${stelle.y - 25}, bubbles: true })); 1`);
  await warten(200);
  a.punkt("Kurve: Doppelklick entfernt ihn", (await a.zahl(".kurve circle")) === punkte);

  await a.klickText(".stile button", "Nebel");
  await warten(300);
  await a.menue("vorher_merken");
  await a.klickText(".stile button", "Sterne");
  await warten(500);
  await warten(300);
  await a.foto("vergleich");
  a.punkt("Gemerktes Vorher im Vergleich", await a.js('!!document.querySelector(".schirm")?.innerText.match(/Vorher|Gemerkt/)'), await a.inhalt(".schirm"));
  await a.menue("vergleichen");

  await a.menue("drehen_rechts");
  await a.menue("spiegeln");
  await warten(500);
  a.punkt("Ausrichtung je Aufnahme gemerkt", Object.keys(a.einstellungen().ausrichtungen).length === 1, a.einstellungen().ausrichtungen);
  await a.menue("ausrichtung_zurueck");
  await warten(400);
  a.punkt("Ausrichtung zurückgesetzt", Object.keys(a.einstellungen().ausrichtungen).length === 0);

  await a.klickText(".rechts [role=tab]", "Stapeln");
  await a.menue("stapeln");
  await bis("Stapeln läuft", () => a.zahl(".fortschritt"));
  await a.klickText(".fortschritt button", "Abbrechen");
  await bis("Stapeln hört auf", async () => (await a.zahl(".fortschritt")) === 0);
  a.punkt("Stapeln abgebrochen, kein halbes Ergebnis", !(await a.inhalt(".rechts")).includes("Letzter Stapel") && (await a.js('document.querySelectorAll(".mitte [role=tab]")[1].disabled')));
  await a.menue("stapeln");
  await a.erwarte("Gestapelt mit Beleg", ".rechts .werte", /37 von 37/, 30_000);
  await a.foto("stapel");

  const ziel = join(a.wo, "ausgabe.png");
  await a.waehle(ziel);
  await a.menue("exportieren");
  await bis("Ausgabe liegt da", () => existsSync(ziel), 20_000).catch(() => {});
  a.punkt("Export geschrieben", existsSync(ziel) && statSync(ziel).size > 1e6);

  await a.klickText(".eintrag", "Panorama 4 x 8");
  await a.erwarte("Panorama offen", ".mitte .leiste h1", /Panorama/);
  await warten(2500);
  await a.foto("panorama");
  a.punkt("Panorama ohne Störung", !/nicht|Fehler/.test(await a.inhalt(".meldung")), await a.inhalt(".mitte .leiste:last-child"));
  await a.menue("seitenleiste");
  await warten(300);
  a.punkt("Seitenleiste ausgeblendet", await a.js('!document.querySelector(".links") || document.querySelector(".links").offsetWidth === 0'));
});
