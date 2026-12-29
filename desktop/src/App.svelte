<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { api } from "./lib/api";
  import { message } from "./lib/format";
  import type { Settings } from "./lib/types";
  import Library from "./routes/Library.svelte";
  import QuickSearch from "./routes/QuickSearch.svelte";

  // The same bundle serves both windows; the window label picks the view.
  const isQuick = !api.demo && getCurrentWindow().label === "quick";

  let settings = $state<Settings | null>(null);
  let failure = $state("");
  let overlay = $state(false);

  $effect(() => {
    api.getSettings().then((s) => (settings = s), (e) => (failure = message(e)));
    const offs = [api.on("settings-changed", (s) => (settings = s as Settings))];
    if (api.demo) offs.push(api.on("quick-shown", (open) => (overlay = !!open)));
    return () => offs.forEach((off) => off());
  });

  $effect(() => {
    if (settings) document.documentElement.dataset.theme = settings.theme;
  });

  function demoShortcut(e: KeyboardEvent) {
    if (api.demo && e.altKey && e.shiftKey && e.code === "KeyV") {
      e.preventDefault();
      overlay = !overlay;
    }
  }
</script>

<svelte:window onkeydown={demoShortcut} />

{#if failure}
  <p class="error fatal">COPIER could not start: {failure}</p>
{:else if isQuick}
  <QuickSearch />
{:else if settings}
  <Library {settings} onquick={api.demo ? () => (overlay = true) : undefined} />
  {#if overlay}
    <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
    <div class="overlay" onclick={(e) => e.target === e.currentTarget && (overlay = false)}>
      <QuickSearch />
    </div>
  {/if}
{/if}
