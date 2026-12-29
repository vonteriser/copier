<script lang="ts">
  import ClipboardItem from "../components/ClipboardItem.svelte";
  import PreviewPanel from "../components/PreviewPanel.svelte";
  import SearchBar from "../components/SearchBar.svelte";
  import { api } from "../lib/api";
  import { message } from "../lib/format";
  import type { Item } from "../lib/types";

  let search = $state("");
  let items = $state<Item[]>([]);
  let index = $state(0);
  let error = $state("");
  let revision = $state(0);
  let input = $state<HTMLInputElement>();

  const current = $derived(items[index] ?? null);

  let request = 0;
  $effect(() => {
    void revision;
    const mine = ++request;
    api.list({ text: search, limit: 50 }).then(
      (list) => {
        if (mine !== request) return;
        items = list;
        index = Math.min(index, Math.max(0, list.length - 1));
      },
      (e) => mine === request && (error = message(e)),
    );
  });

  $effect(() => {
    input?.focus();
    const offs = [
      api.on("history-changed", () => revision++),
      api.on("quick-shown", () => {
        search = "";
        index = 0;
        error = "";
        revision++;
        setTimeout(() => input?.focus(), 0);
      }),
    ];
    return () => offs.forEach((off) => off());
  });

  async function choose(item: Item | null) {
    if (!item) return;
    try {
      await api.copy(item.id);
      index = 0;
      await api.hideQuick();
    } catch (e) {
      error = message(e);
    }
  }

  function keys(e: KeyboardEvent) {
    const moves: Record<string, number> = { ArrowDown: 1, ArrowUp: -1, PageDown: 6, PageUp: -6 };
    if (e.key in moves) {
      e.preventDefault();
      index = Math.min(items.length - 1, Math.max(0, index + moves[e.key]));
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (e.ctrlKey) api.showLibrary();
      else choose(current);
    } else if (e.key === "Escape") {
      e.preventDefault();
      api.hideQuick();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="quick" onkeydown={keys}>
  <SearchBar bind:value={() => search, (v) => ((search = v), (index = 0))} bind:input large />
  <div class="quick-body">
    <div class="list" role="listbox" aria-label="Results">
      {#each items as item, i (item.id)}
        <ClipboardItem {item} selected={i === index} onclick={() => (index = i)} ondblclick={() => choose(item)} />
      {:else}
        <div class="empty">{search ? "No matches." : "Copy something with Ctrl+C."}</div>
      {/each}
    </div>
    <PreviewPanel item={current} compact />
  </div>
  <footer>
    {#if error}<span class="error">{error}</span>{/if}
    <span><kbd>↑</kbd><kbd>↓</kbd> move</span><span><kbd>Enter</kbd> copy</span><span><kbd>Ctrl</kbd><kbd>Enter</kbd> library</span><span><kbd>Esc</kbd> close</span>
  </footer>
</div>
