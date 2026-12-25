<script lang="ts">
  // Eine Taste, die eine Tat ausführt. Sie ist gesperrt, solange diese nicht wirkt, und zeigt an, was eingeschaltet ist.
  import { geht, taten, tun } from "../lib/tun.svelte";

  let { tat, icon, titel, text = "", art = "" }: {
    tat: string; icon?: string; titel?: string; text?: string; art?: string;
  } = $props();
  const an = $derived(taten[tat]?.an?.());
</script>

<button class={["taste", art, { nur: !text }]} title={titel ?? text} aria-label={titel ?? text} aria-pressed={an} disabled={!geht(tat)} onclick={() => tun(tat)}>
  {#if icon}<i class="fa-solid fa-{icon}"></i>{/if}{text}
</button>
