<script lang="ts">
  import { api } from "../lib/api";
  import { kindLabel, message, size } from "../lib/format";
  import type { Collection, Detail, Item } from "../lib/types";
  import CodeViewer from "../viewers/CodeViewer.svelte";
  import FileViewer from "../viewers/FileViewer.svelte";
  import ImageViewer from "../viewers/ImageViewer.svelte";
  import TextViewer from "../viewers/TextViewer.svelte";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon from "./Icon.svelte";

  let { item, collections = [], compact = false, onnotice = () => {} }: {
    item: Item | null;
    collections?: Collection[];
    compact?: boolean;
    onnotice?: (text: string) => void;
  } = $props();

  let detail = $state<Detail | null>(null);
  let error = $state("");

  $effect(() => {
    const id = item?.id;
    // Re-fetch when mutable fields change, not only when the selection does.
    void [item?.pinned, item?.kind, item?.collection_id, item?.copy_count];
    if (id === undefined) {
      detail = null;
      return;
    }
    let current = true;
    api.get(id).then(
      (d) => current && ((detail = d), (error = "")),
      (e) => current && ((detail = null), (error = message(e))),
    );
    return () => (current = false);
  });

  async function run(action: Promise<unknown>, done?: string) {
    try {
      const result = await action;
      if (done && result !== false) onnotice(done);
    } catch (e) {
      onnotice(message(e));
    }
  }
</script>

<article class="preview-panel" class:compact>
  {#if !detail}
    <div class="empty">{error || "Select an entry to preview it."}</div>
  {:else}
    {@const d = detail}
    <header>
      <div class="facts">
        <strong>{kindLabel(d.kind)}{d.kind === "code" && d.language ? ` · ${d.language}` : ""}</strong>
        <span>
          {#if d.kind === "image"}{d.width} × {d.height} · {/if}{size(d.byte_size)}
          {#if d.kind === "text" || d.kind === "code"} · {d.text.length.toLocaleString()} chars{/if}
          {#if !compact} · first copied {new Date(d.created_at).toLocaleString()} · used {d.copy_count}×{/if}
        </span>
      </div>
      {#if !compact}
        <div class="actions">
          <button class="btn primary" onclick={() => run(api.copy(d.id), "Copied to clipboard")}><Icon name="copy" size={14} /> Copy</button>
          <button class="btn" class:active={d.pinned} onclick={() => run(api.pin(d.id, !d.pinned))}><Icon name="pin" size={14} /> {d.pinned ? "Pinned" : "Pin"}</button>
          {#if d.kind === "image"}<button class="btn" onclick={() => run(api.exportImage(d.id), "Image exported")}>Export PNG</button>{/if}
          {#if d.kind === "text" || d.kind === "code"}
            <button class="btn" title="Correct the detected type" onclick={() => run(api.setKind(d.id, d.kind === "code" ? "text" : "code"))}>
              Treat as {d.kind === "code" ? "text" : "code"}
            </button>
          {/if}
          <select aria-label="Collection" value={d.collection_id ?? 0} onchange={(e) => run(api.setCollection([d.id], Number(e.currentTarget.value) || null))}>
            <option value={0}>No collection</option>
            {#each collections as c}<option value={c.id}>{c.name}</option>{/each}
          </select>
          <ConfirmButton confirmLabel="Delete?" title="Delete entry" onconfirm={() => run(api.remove([d.id]), "Deleted")}><Icon name="trash" size={14} /></ConfirmButton>
        </div>
      {/if}
    </header>
    <div class="viewer">
      {#key d.id}
        {#if d.kind === "image"}<ImageViewer detail={d} />
        {:else if d.kind === "code"}<CodeViewer detail={d} />
        {:else if d.kind === "audio" || d.kind === "file_reference"}<FileViewer detail={d} />
        {:else}<TextViewer detail={d} onopen={compact ? undefined : () => run(api.openLink(d.id))} />{/if}
      {/key}
    </div>
  {/if}
</article>
