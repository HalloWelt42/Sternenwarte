<script lang="ts">
  // Eigene Notiz zu einem Objekt; sie sichert sich beim Tippen von selbst
  import { einstellen, z } from "../lib/zustand.svelte";

  let { objekt }: { objekt: string } = $props();

  function setzen(text: string) {
    const notizen = { ...z.einstellungen.notizen, [objekt]: text };
    if (!text.trim()) delete notizen[objekt];
    einstellen({ notizen });
  }
</script>

<label class="stapel eng">
  <b>Notiz</b>
  <textarea class="feld notiz" rows="2" placeholder="Filter, Belichtung, was beim nächsten Mal anders" value={z.einstellungen.notizen[objekt] ?? ""} oninput={(e) => setzen(e.currentTarget.value)}></textarea>
</label>
