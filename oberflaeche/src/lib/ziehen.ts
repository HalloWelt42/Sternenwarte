// Strecke seit dem letzten Ereignis. Gerechnet aus der Lage des Zeigers, weil `movementX` je nach Gerät und Bildschirm
// etwas anderes misst.
export function strecke() {
  let zuletzt = { x: 0, y: 0 };
  return {
    beginnen: (e: PointerEvent) => void (zuletzt = { x: e.clientX, y: e.clientY }),
    weiter(e: PointerEvent): [number, number] {
      const weg: [number, number] = [e.clientX - zuletzt.x, e.clientY - zuletzt.y];
      zuletzt = { x: e.clientX, y: e.clientY };
      return weg;
    },
  };
}
