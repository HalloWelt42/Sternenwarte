<script lang="ts">
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { begleiten } from "./lib/begleiten.svelte";
  import { h } from "./lib/himmel.svelte";
  import { menueFolgen, tun, vollbild } from "./lib/tun.svelte";
  import { w } from "./lib/wissen.svelte";
  import { z } from "./lib/zustand.svelte";
  import Dunkelkammer from "./teile/Dunkelkammer.svelte";
  import Draussen from "./teile/Draussen.svelte";
  import Einstellungen from "./teile/Einstellungen.svelte";
  import Hilfe from "./teile/Hilfe.svelte";
  import Importblatt from "./teile/Importblatt.svelte";
  import Kopf from "./teile/Kopf.svelte";
  import Meldungen from "./teile/Meldungen.svelte";
  import Sammelblatt from "./teile/Sammelblatt.svelte";
  import Sternkompass from "./teile/Sternkompass.svelte";
  import Wissen from "./teile/Wissen.svelte";

  begleiten();
  $effect(menueFolgen);
  $effect(() => {
    void w.lesen();
    void h.felderHolen();
    const menue = listen<string>("menue", (e) => tun(e.payload));
    // Vollbild lässt sich auch über den grünen Knopf und das System verlassen
    const groesse = getCurrentWindow().onResized(async () => {
      if (z.vollbild && !(await getCurrentWindow().isFullscreen())) z.vollbild = false;
    });
    return () => {
      void menue.then((aus) => aus());
      void groesse.then((aus) => aus());
    };
  });

  function taste(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    if (z.blatt) z.blatt = null;
    else if (z.vollbild) void vollbild(false);
  }
</script>

<svelte:window onkeydown={taste} />

<div class={["fenster", { voll: z.vollbild }]} inert={z.blatt !== null}>
  <Kopf />
  {#if z.bereich === "dunkelkammer"}<Dunkelkammer />
  {:else if z.bereich === "sternkompass"}<Sternkompass />
  {:else if z.bereich === "draussen"}<Draussen />
  {:else}<Wissen />{/if}
</div>
{#if z.blatt === "einstellungen"}<Einstellungen />
{:else if z.blatt === "import"}<Importblatt />
{:else if z.blatt === "sammeln"}<Sammelblatt />
{:else if z.blatt === "hilfe"}<Hilfe />{/if}
<Meldungen />
