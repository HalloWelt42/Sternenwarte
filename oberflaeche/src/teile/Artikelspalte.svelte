<script lang="ts">
  import { MOND, SONNE } from "../lib/himmel.svelte";
  import { kompassAuf } from "../lib/tun.svelte";
  import { w } from "../lib/wissen.svelte";
  import { z } from "../lib/zustand.svelte";
  import Artikelpflege from "./Artikelpflege.svelte";

  const objekt = $derived([...z.fest.objekte, MOND, SONNE].find((o) => o.artikel === w.schluessel));
</script>

<aside class="spalte rechts">
  <div class="rollt polster stapel">
    {#if objekt}<button class="taste" onclick={() => kompassAuf(objekt)}><i class="fa-solid fa-compass"></i>Am Himmel zeigen</button>{/if}
    <Artikelpflege />
  </div>
</aside>
