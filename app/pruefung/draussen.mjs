import { execFileSync } from "node:child_process";
import { join } from "node:path";
import { bis, rundgang, warten } from "./probe.mjs";

/** Mittlere Farbe des Fensters in Rot, Grün, Blau */
// Der Bildschirm hat einen eigenen Farbraum; erst zurück in sRGB, sonst sieht reines Rot nach etwas Grün und Blau aus
const farbe = (datei) => execFileSync("python3", ["-c", "import sys, io; from PIL import Image, ImageCms, ImageStat; b = Image.open(sys.argv[1]); p = b.info.get('icc_profile'); r = b.convert('RGB'); r = ImageCms.profileToProfile(r, io.BytesIO(p), ImageCms.createProfile('sRGB')) if p else r; print(*ImageStat.Stat(r.crop((0, 60, 1440, 860))).mean)", datei]).toString().trim().split(" ").map(Number);

await rundgang(async (a) => {
  await a.menue("draussen");
  await a.erwarte("Ausrichten nennt den Himmelspol", ".rechts", /0°\s*Norden\s*52,5°\s*hoch[\s\S]*37° nach Norden/);
  await a.erwarte("Ohne Ziel steht da, was zu tun ist", ".links section", /Unten eines wählen/);
  await a.klick(".links .objekt");
  await a.erwarte("Ziel mit Richtung und Höhe", ".links section", /\d+°\s*[NSWO]+\s*-?\d+°\s*hoch[\s\S]*\d+ F(aust|äuste) über/);
  await a.erwarte("Lohnende Ziele, die jetzt hoch stehen", ".links .objekt", /\d+°/);
  await a.erwarte("Helle Sterne zum Anpeilen", ".rechts .objekt", /\d+°/);
  const ziel = await a.inhalt(".rechts .objekt b");
  await a.klick(".rechts .objekt");
  await warten(400);
  a.punkt("Stern gewählt", (await a.inhalt(".links h1")) === ziel, ziel);
  await a.foto("normal");
  await a.menue("rotlicht");
  await warten(600);
  await a.foto("rot");
  const [r, g, b] = farbe(await a.bild(join(a.wo, "rot.png")));
  a.punkt("Rotlicht ohne Blau und Grün", r > 5 && g < 1.5 && b < 1.5, [r, g, b].map((w) => w.toFixed(1)).join(" / "));
  a.punkt("Rotlicht gemerkt", a.einstellungen().rotlicht);
  await a.menue("sternkompass");
  await warten(500);
  await a.foto("rot-kompass");
  await a.menue("rotlicht");
  await bis("wieder normal", () => a.js('document.documentElement.dataset.licht === "normal"'));
});
