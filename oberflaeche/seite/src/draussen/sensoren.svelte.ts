// Der Himmel dreht sich mit dem Gerät. Hier kommen die Meldungen der Bewegungssensoren an; gerechnet wird in lage.ts.
import { zahl } from "../../../src/lib/format";
import { h } from "../../../src/lib/himmel.svelte";
import { melden } from "../../../src/lib/meldungen.svelte";
import { ANSICHTEN, winkel, type Achsen } from "../../../src/lib/projektion";
import { einstellen } from "../../../src/lib/zustand.svelte";
import type { Blick } from "../../../src/vertrag/Blick";
import { blickachsen, blickrichtung, geglaettet, neigung, versatzNachKurs, versatzNachNorden, type Drehung } from "./lage";

interface Meldung extends DeviceOrientationEvent {
  /** Kurs der Oberkante, nur in Safari */
  webkitCompassHeading?: number;
  webkitCompassAccuracy?: number;
}
type MitErlaubnis = typeof DeviceOrientationEvent & { requestPermission?: () => Promise<PermissionState> };

/** So lange darf die erste Meldung brauchen. */
const FRIST = 2_500;
/** Bleibt die gewöhnliche Meldung so lange aus, zählt die nach Norden ausgerichtete allein. */
const STILLE = 500;
/** In dieser Zeit holt die Karte den größten Teil einer Bewegung ein. */
const TRAEGHEIT = 70;
/** Wie stark jede neue Meldung des Kompasses den Norden nachzieht */
const NACHZUG = 0.04;
/** Zeigt das Gerät beim Nachstellen weiter daneben, war ein anderer Stern gemeint. */
const DANEBEN = 15;

class Sensoren {
  /** Nur Geräte, die man in der Hand hält, haben etwas davon. */
  vorhanden = typeof DeviceOrientationEvent !== "undefined" && matchMedia("(pointer: coarse)").matches;
  laeuft = $state(false);
  folgt = $state(false);
  /** Woher die Himmelsrichtung kommt */
  norden = $state<"kompass" | "stern" | null>(null);
  /** Wie schräg die Rückseite liegt */
  neigung = $state<number | null>(null);

  private drehung: Drehung | null = null;
  private gemeldet = 0;
  private achsen: Achsen | null = null;
  private versatz = 0;
  private hub = 0;
  private bild = 0;
  private wach: WakeLockSentinel | null = null;

  /** Muss direkt aus einem Tippen heraus laufen, sonst fragt Safari nicht nach der Erlaubnis. */
  async starten(): Promise<boolean> {
    if (this.laeuft) return true;
    const erlaubnis = await (DeviceOrientationEvent as MitErlaubnis).requestPermission?.().catch(() => "denied" as const);
    if (erlaubnis === "denied") {
      melden("Der Browser gibt die Bewegungssensoren nicht frei. Schließe die Seite ganz und öffne sie neu, dann fragt er noch einmal.");
      return false;
    }
    [this.drehung, this.achsen, this.norden, this.versatz, this.hub] = [null, null, null, 0, 0];
    addEventListener("deviceorientation", this.melden);
    addEventListener("deviceorientationabsolute", this.ausgerichtet as EventListener);
    this.laeuft = true;
    if (await this.kommtEtwas()) return true;
    this.beenden();
    melden("Dieses Gerät meldet keine Bewegung. Die Karte lässt sich mit dem Finger drehen.");
    return false;
  }
  private async kommtEtwas(): Promise<boolean> {
    for (const ende = performance.now() + FRIST; performance.now() < ende; ) {
      if (this.drehung) return true;
      await new Promise((r) => setTimeout(r, 50));
    }
    return false;
  }
  beenden(): void {
    this.loslassen();
    removeEventListener("deviceorientation", this.melden);
    removeEventListener("deviceorientationabsolute", this.ausgerichtet as EventListener);
    [this.laeuft, this.neigung] = [false, null];
  }

  /** Die Karte folgt dem Gerät. */
  async folgen(): Promise<void> {
    if (!(await this.starten())) return;
    einstellen({ karte: "himmel" });
    this.folgt = true;
    let zuletzt = performance.now();
    const schritt = (jetzt: number) => {
      this.bild = requestAnimationFrame(schritt);
      if (!this.drehung) return;
      const schirm = screen.orientation?.angle ?? 0;
      this.achsen = geglaettet(this.achsen, blickachsen(this.drehung, schirm), 1 - Math.exp((zuletzt - jetzt) / TRAEGHEIT));
      zuletzt = jetzt;
      const neu = blickrichtung(this.achsen, this.versatz, this.hub);
      const a = h.ansichten.himmel;
      const bewegt = Math.max(Math.abs(winkel(neu.azimut, a.azimut)), Math.abs(neu.hoehe - a.hoehe), Math.abs(winkel(neu.rolle, a.rolle ?? 0)));
      // Eine ruhige Hand lässt die Karte stehen und schont den Akku
      if (bewegt > 0.02) h.ansichten.himmel = { ...a, ...neu };
    };
    this.bild = requestAnimationFrame(schritt);
    document.addEventListener("visibilitychange", this.wachbleiben);
    this.wachbleiben();
  }
  /** Die Karte bleibt stehen, wo sie ist, und liegt wieder waagerecht. */
  loslassen(): void {
    if (!this.folgt) return;
    this.folgt = false;
    cancelAnimationFrame(this.bild);
    const { azimut, hoehe, weite } = h.ansichten.himmel;
    h.ansichten.himmel = { ...ANSICHTEN.himmel, azimut, hoehe: Math.max(-30, Math.min(89, hoehe)), weite };
    document.removeEventListener("visibilitychange", this.wachbleiben);
    void this.wach?.release().catch(() => {});
    this.wach = null;
  }
  /** Das Gerät zeigt genau auf eine bekannte Stelle: Danach richten sich Richtung und Höhe. */
  nachstellen(name: string, ziel: Blick): boolean {
    if (!this.achsen) return false;
    const roh = blickrichtung(this.achsen);
    const hub = ziel.hoehe - roh.hoehe;
    if (Math.abs(hub) > DANEBEN) {
      melden(`Das Gerät zeigt ${zahl(roh.hoehe)}° hoch, ${name} steht aber ${zahl(ziel.hoehe)}° hoch. Halte noch einmal genau darauf.`);
      return false;
    }
    [this.versatz, this.hub, this.norden] = [winkel(ziel.azimut, roh.azimut), hub, "stern"];
    return true;
  }

  private melden = (e: Meldung) => {
    if (e.alpha === null || e.beta === null || e.gamma === null) return;
    const d = { alpha: e.alpha, beta: e.beta, gamma: e.gamma };
    this.uebernehmen(d);
    this.gemeldet = performance.now();
    if (typeof e.webkitCompassHeading === "number" && (e.webkitCompassAccuracy ?? 0) >= 0) this.nord(versatzNachKurs(d, e.webkitCompassHeading));
    else if (e.absolute) this.nord(0);
  };
  private ausgerichtet = (e: Meldung) => {
    if (e.alpha === null || e.beta === null || e.gamma === null) return;
    const d = { alpha: e.alpha, beta: e.beta, gamma: e.gamma };
    if (this.drehung && performance.now() - this.gemeldet < STILLE) return this.nord(versatzNachNorden(this.drehung, d));
    this.uebernehmen(d);
    this.nord(0);
  };
  private uebernehmen(d: Drehung): void {
    this.drehung = d;
    // Ganze Zehntel reichen zum Ablesen, dann zittert die Anzeige weniger
    this.neigung = Math.round(neigung(d) * 10) / 10;
  }
  private nord(versatz: number | null): void {
    if (versatz === null || this.norden === "stern") return;
    this.versatz = this.norden === null ? versatz : this.versatz + winkel(versatz, this.versatz) * NACHZUG;
    this.norden = "kompass";
  }
  /** Der Schirm bleibt an, solange die Karte folgt. */
  private wachbleiben = () => {
    if (document.visibilityState !== "visible") return;
    void navigator.wakeLock?.request("screen").then((w) => {
      if (this.folgt) this.wach = w;
      else void w.release();
    }).catch(() => {});
  };
}
export const s = new Sensoren();
