<script lang="ts">
  import Icon from "../components/Icon.svelte";
  import type { Detail } from "../lib/types";

  let { detail }: { detail: Detail } = $props();
  const files = $derived(detail.text.split("\n"));
</script>

<ul class="files">
  {#each files as path}
    <li class:missing={detail.missing_files.includes(path)}>
      <Icon name={detail.kind} size={18} />
      <div>
        <strong>{path.split(/[\\/]/).pop()}</strong>
        <span>{path}</span>
        {#if detail.missing_files.includes(path)}<em>No longer at this location</em>{/if}
      </div>
    </li>
  {/each}
</ul>
<p class="note">
  COPIER keeps a reference to these files, not a second copy. Copy puts them back on the clipboard so you can paste them in Explorer.
  {#if detail.kind === "audio"}Audio playback and trimming are planned and not part of this version.{/if}
</p>
