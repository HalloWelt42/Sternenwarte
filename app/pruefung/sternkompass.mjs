import { bis, rundgang, warten } from "./probe.mjs";

await rundgang(async (a) => {
  await a.menue("sternkompass");
  await a.erwarte("Objekt der Aufnahme ist das Ziel", ".rechts h1", /\S/);
  const titel = () => a.inhalt(".rechts h1");
  const zeit = () => a.inhalt(".zeitpunkt");
  const waehlen = async (suche) => {
    await a.eingeben(".links input[type=search]", suche);
    await warten(500);
    await a.js('document.querySelector(".links .objekt")?.click(); 1');
    await warten(300);
  };

  await waehlen("HD 48915");
  a.punkt("Suche nach HD-Nummer", (await titel()) === "Sirius", await titel());
  await waehlen("arktur");
  a.punkt("Suche nach Namen", (await titel()) === "Arktur", await titel());
  await a.eingeben(".links input[type=search]", "gibtesnicht");
  await a.erwarte("Suche ohne Treffer sagt es", ".links .rollt", /Nichts gefunden/);

  await waehlen("Kapella");
  const h = await a.js('document.querySelector(".steckbrief, .rechts").innerText.match(/Höhe[^\\n]*\\n([^\\n]*)/)?.[1]');
  a.punkt("Höhe des Ziels im Steckbrief", /°/.test(h ?? ""), h ?? "");
  await a.klickText(".links [role=tab]", "Nacht");
  await a.erwarte("Plan für die Nacht", ".nachtkopf", /dunkel \d\d:\d\d bis/);
  await a.klickText(".links .objekt", "Plejaden");
  await warten(1500);
  a.punkt("Bild im Steckbrief geladen", (await a.js('document.querySelector(".titelbild")?.naturalWidth ?? 0')) > 200);
  a.punkt("Vorschlag gewählt, Zeit gestellt", (await titel()) === "Plejaden" && (await a.js('document.querySelector("[aria-label=Uhrzeit]").value')) > 0, await zeit());
  await a.menue("karte_himmel");
  await a.menue("zentrieren");
  await warten(400);
  const mitte = await a.mitte(".himmel canvas");
  await a.maus(await a.mitte(".kugeln button:nth-child(2) canvas"));
  await warten(200);
  const sonne = await titel();
  await a.maus(mitte);
  await warten(400);
  a.punkt("Klick in die Karte wählt das Objekt", sonne === "Sonne" && (await titel()) === "Plejaden", `${sonne}, dann ${await titel()}`);
  await a.foto("himmel");

  const t0 = await zeit();
  const r = await a.js('(() => { const r = document.querySelector("[aria-label=Uhrzeit]").getBoundingClientRect(); return { x: r.x + r.width * 0.6, y: r.y + r.height / 2 } })()');
  await a.maus(r);
  await warten(300);
  const t1 = await zeit();
  await a.maus(await a.mitte("svg.nacht", -60, -20));
  await warten(300);
  const t2 = await zeit();
  await a.klick('[aria-label="Einen Tag weiter"]');
  await warten(300);
  const t3 = await zeit();
  a.punkt("Zeitregler, Nachtkurve und Tag weiter stellen die Zeit", new Set([t0, t1, t2, t3]).size === 4, [t0, t1, t2, t3].join(" / "));
  await a.menue("jetzt");
  await warten(300);
  const uhr = new Date().toTimeString().slice(0, 4);
  a.punkt("Jetzt läuft wieder mit der Uhr", (await zeit()).includes(uhr), await zeit());

  const lage = () => a.js('document.querySelector(".kugeln").innerText');
  const [anfang, kugeln] = [await zeit(), await lage()];
  await a.js(`window.__bilder = 0; const zaehle = () => { __bilder += 1; if (performance.now() < __ende) requestAnimationFrame(zaehle); }; window.__ende = performance.now() + 2000; requestAnimationFrame(zaehle); 1`);
  await a.menue("abspielen");
  await warten(2100);
  const [mitten, flott] = [await zeit(), await a.js("window.__bilder")];
  await a.foto("zeitraffer");
  await a.menue("abspielen");
  await warten(300);
  const halt = await zeit();
  await warten(500);
  a.punkt("Zeitraffer läuft und hält an", mitten !== anfang && halt === (await zeit()), `${anfang} bis ${halt}`);
  a.punkt("Kugeln und Höhen gehen mit", kugeln !== (await lage()));
  a.punkt("Zeitraffer läuft flüssig", flott > 60, `${Math.round(flott / 2)} Bilder je Sekunde`);
  await a.eingeben(".tempo", "tage", "change");
  await a.menue("abspielen");
  await warten(1200);
  await a.menue("abspielen");
  await warten(200);
  a.punkt("Tage behalten die Uhrzeit", (await zeit()).slice(-5) === halt.slice(-5) && (await zeit()) !== halt, await zeit());
  await a.menue("jetzt");
  await warten(300);

  const k = await a.mitte(".kugeln button:nth-child(3) canvas");
  await a.maus(k, { x: k.x + 40, y: k.y + 15 });
  await warten(200);
  a.punkt("Ziehen an einer Kugel wechselt das Ziel nicht", (await titel()) === "Plejaden");

  await a.eingeben("textarea.notiz", "Nur bei klarem Himmel");
  await a.menue("aufnahmen");
  await a.menue("karte_panorama");
  await warten(500);
  await a.neustart();
  await a.menue("sternkompass");
  await a.klickText(".links [role=tab]", "Objekte");
  await warten(800);
  await waehlen("Plejaden");
  a.punkt("Notiz nach dem Neustart noch da", (await a.js('document.querySelector("textarea.notiz").value')) === "Nur bei klarem Himmel");
  a.punkt("Schalter und Kartenart gemerkt", !a.einstellungen().aufnahmen && a.einstellungen().karte === "panorama");

  await a.klick('[aria-label="Instrument und Filter"]');
  await warten(200);
  const vorher = await a.inhalt(".links .reihe.trenner .leise");
  await a.eingeben(".links select", "DWARF 3 Weitwinkel", "change");
  await warten(700);
  a.punkt("Anderes Instrument, andere Auswahl", vorher !== (await a.inhalt(".links .reihe.trenner .leise")), `${vorher} auf ${await a.inhalt(".links .reihe.trenner .leise")}`);
  await a.foto("filter");
});
