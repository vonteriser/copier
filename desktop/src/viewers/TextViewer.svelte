<script lang="ts">
  import type { Detail } from "../lib/types";

  let { detail, onopen }: { detail: Detail; onopen?: () => void } = $props();

  // Rendering many megabytes would stall the window; Copy still gives everything.
  const LIMIT = 100_000;
  const shown = $derived(detail.text.slice(0, LIMIT));
  const host = $derived.by(() => {
    if (detail.kind !== "link") return null;
    try {
      const t = detail.text.trim();
      const url = new URL(/^www\./i.test(t) ? `https://${t}` : t);
      return { host: url.host || url.protocol.replace(":", ""), path: url.pathname + url.search };
    } catch {
      return null;
    }
  });
</script>

{#if host}
  <div class="linkcard">
    <strong>{host.host}</strong>
    <span>{host.path}</span>
    {#if onopen}<button class="btn" onclick={onopen}>Open in browser</button>{/if}
  </div>
{/if}
<pre class="textview">{shown}</pre>
{#if detail.text.length > LIMIT}
  <p class="note">Showing the first {LIMIT.toLocaleString()} characters of {detail.text.length.toLocaleString()}. Copy returns the whole entry.</p>
{/if}
