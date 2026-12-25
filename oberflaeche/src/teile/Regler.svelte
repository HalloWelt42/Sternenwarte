<script lang="ts">
  import { zahl } from "../lib/format";

  let { name, wert, von, bis, schritt, stellen = 0, einheit = "", sperre = false, vorgabe, setzen }: {
    name: string; wert: number; von: number; bis: number; schritt: number; stellen?: number; einheit?: string;
    sperre?: boolean; vorgabe?: number; setzen: (w: number) => void;
  } = $props();
</script>

<label class={["regler", { gesperrt: sperre }]} title={vorgabe === undefined ? undefined : `Doppelklick: ${zahl(vorgabe, stellen)}${einheit}`}>
  <span class="kurz">{name}</span><span class="zahl">{zahl(wert, stellen)}{einheit}</span>
  <input
    type="range" min={von} max={bis} step={schritt} value={wert} disabled={sperre}
    oninput={(e) => setzen(e.currentTarget.valueAsNumber)}
    ondblclick={() => vorgabe !== undefined && setzen(vorgabe)}
  />
</label>
