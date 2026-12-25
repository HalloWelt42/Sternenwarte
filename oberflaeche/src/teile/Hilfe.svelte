<script lang="ts">
  import Blatt from "./Blatt.svelte";

  const TEILE: [string, [string, string][]][] = [
    ["Bild und Karte", [
      ["Rad oder Spreizen", "Größer und kleiner, um den Zeiger herum"],
      ["Ziehen", "Verschieben, in der Karte umsehen"],
      ["Doppelklick aufs Bild", "Wechselt zwischen eingepasst und 100 %"],
      ["Cmd 0", "Alles zeigen"],
      ["Ctrl Cmd F, Esc", "Vollbild ein und aus"],
    ]],
    ["Dunkelkammer", [
      ["Klick in die Kurve", "Setzt einen Punkt, Doppelklick entfernt ihn"],
      ["Doppelklick auf einen Regler", "Zurück auf die Vorgabe des Stils"],
      ["Cmd B", "Stapelt die Einzelbilder"],
      ["Cmd L, Shift Cmd R", "Dreht nach links und rechts"],
      ["Cmd E", "Exportiert als PNG, TIFF mit 16 Bit oder JPEG"],
    ]],
    ["Sternkompass", [
      ["Klick auf Stern oder Objekt", "Zeigt Steckbrief und Nachtverlauf"],
      ["Nacht", "Lohnende Ziele, das beste zuerst; ein Klick stellt die beste Zeit ein"],
      ["Lila Rahmen", "Eigene Aufnahme an ihrer Stelle"],
      ["Gelbe Linie", "Weg des Ziels, kräftig bei Dunkelheit"],
      ["Roter Rahmen", "Das passt auf ein Bild des Instruments"],
      ["Ziehen an einer Kugel", "Dreht und neigt alle drei, Doppelklick stellt sie zurück"],
      ["Klick auf Sonnen- oder Mondkugel", "Wählt Sonne oder Mond als Ziel"],
      ["Ziehen in der Nachtkurve", "Stellt die Uhrzeit"],
      ["Zeitraffer", "Spielt die Nacht ab, oder Abend für Abend zur selben Uhrzeit"],
    ]],
    ["Draußen", [
      ["Ausrichten", "Wohin die Drehachse für den EQ-Modus zeigen muss"],
      ["Faust", "Am ausgestreckten Arm etwa 10° am Himmel"],
      ["Shift Cmd D", "Rotlicht, wirkt in allen Bereichen"],
    ]],
    ["Überall", [["Cmd 1 bis 4", "Dunkelkammer, Sternkompass, Wissen, Draußen"], ["Cmd I", "Vom Teleskop importieren"], ["Cmd R", "Arbeitsordner neu einlesen"]]],
  ];
</script>

<Blatt titel="Hilfe" breite="40rem">
  <div class="formular">
    {#each TEILE as [name, zeilen] (name)}
      <h2>{name}</h2>
      {#each zeilen as [was, tut] (was)}<span>{was}</span><span class="leise">{tut}</span>{/each}
    {/each}
  </div>
</Blatt>
