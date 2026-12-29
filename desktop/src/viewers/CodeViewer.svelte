<script lang="ts">
  import { highlight } from "../lib/highlight";
  import type { Detail } from "../lib/types";

  let { detail }: { detail: Detail } = $props();

  const LIMIT = 100_000;
  const code = $derived(detail.text.slice(0, LIMIT).replace(/\r\n/g, "\n").replace(/\n$/, ""));
  const numbers = $derived(Array.from({ length: code.split("\n").length }, (_, i) => i + 1).join("\n"));
</script>

<div class="codeview">
  <pre class="gutter" aria-hidden="true">{numbers}</pre>
  <pre class="code"><code class="hljs">{@html highlight(code, detail.language)}</code></pre>
</div>
{#if detail.text.length > LIMIT}<p class="note">Preview truncated. Copy returns the whole entry.</p>{/if}
