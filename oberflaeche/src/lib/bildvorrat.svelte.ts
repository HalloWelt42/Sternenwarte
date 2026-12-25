// Bilder für die Karte. Sie kommen nach und nach; wer hier nachsieht, zeichnet neu, sobald eines angekommen ist.
export class Bildvorrat {
  private angekommen = $state(0);
  private bilder = new Map<string, HTMLImageElement | null>();

  holen(schluessel: string, adresse: string): HTMLImageElement | null {
    void this.angekommen;
    if (!this.bilder.has(schluessel)) {
      this.bilder.set(schluessel, null);
      const b = new Image();
      b.onload = () => {
        this.bilder.set(schluessel, b);
        this.angekommen += 1;
      };
      b.src = adresse;
    }
    return this.bilder.get(schluessel) ?? null;
  }
}
