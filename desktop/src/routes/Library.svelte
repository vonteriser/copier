<script lang="ts">
  import ClipboardItem from "../components/ClipboardItem.svelte";
  import ConfirmButton from "../components/ConfirmButton.svelte";
  import PreviewPanel from "../components/PreviewPanel.svelte";
  import SearchBar from "../components/SearchBar.svelte";
  import Sidebar, { type Filter } from "../components/Sidebar.svelte";
  import { api } from "../lib/api";
  import { message } from "../lib/format";
  import type { Collection, Item, Settings as AppSettings } from "../lib/types";
  import CompareViewer from "../viewers/CompareViewer.svelte";
  import Settings from "./Settings.svelte";

  let { settings, onquick }: { settings: AppSettings; onquick?: () => void } = $props();

  const PAGE = 100;
  let view = $state<"library" | "settings">("library");
  let filter = $state<Filter>({ kind: null, collection: null, pinned: false });
  let search = $state("");
  let oldest = $state(false);
  let limit = $state(PAGE);
  let items = $state<Item[]>([]);
  let collections = $state<Collection[]>([]);
  let selected = $state<number | null>(null);
  let marked = $state<number[]>([]);
  let comparing = $state<[number, number] | null>(null);
  let loading = $state(true);
  let notice = $state("");
  let revision = $state(0);
  let searchInput = $state<HTMLInputElement>();
  let noticeTimer: ReturnType<typeof setTimeout>;

  const current = $derived(items.find((i) => i.id === selected) ?? null);
  const comparable = $derived.by(() => {
    if (marked.length !== 2) return false;
    const [a, b] = marked.map((id) => items.find((i) => i.id === id)?.kind);
    const textual = (k?: string) => k === "text" || k === "code" || k === "link";
    return (textual(a) && textual(b)) || (a === "image" && b === "image");
  });

  function say(text: string) {
    notice = text;
    clearTimeout(noticeTimer);
    noticeTimer = setTimeout(() => (notice = ""), 4000);
  }

  $effect(() => {
    const offs = [
      api.on("history-changed", () => revision++),
      api.on("capture-error", (m) => say(String(m))),
    ];
    return () => offs.forEach((off) => off());
  });

  // New search or filter: start from the top again.
  $effect(() => {
    void [search, filter, oldest];
    limit = PAGE;
    marked = [];
    comparing = null;
  });

  let request = 0;
  $effect(() => {
    void revision;
    const query = { text: search, kind: filter.kind, collection_id: filter.collection, pinned_only: filter.pinned, oldest_first: oldest, limit };
    const mine = ++request;
    Promise.all([api.list(query), api.collections()]).then(
      ([list, cols]) => {
        if (mine !== request) return;
        // Keep following the top entry unless the user has moved elsewhere.
        const following = selected === null || selected === items[0]?.id;
        items = list;
        collections = cols;
        loading = false;
        marked = marked.filter((id) => list.some((i) => i.id === id));
        if (following || !list.some((i) => i.id === selected)) selected = list[0]?.id ?? null;
      },
      (e) => {
        if (mine !== request) return;
        loading = false;
        say(message(e));
      },
    );
  });

  function click(item: Item, e: MouseEvent) {
    comparing = null;
    if (e.ctrlKey || e.metaKey) {
      const base = marked.length || selected === null || selected === item.id ? marked : [selected];
      marked = base.includes(item.id) ? base.filter((x) => x !== item.id) : [...base, item.id];
    } else if (e.shiftKey && selected !== null) {
      const a = items.findIndex((i) => i.id === selected);
      const b = items.findIndex((i) => i.id === item.id);
      marked = items.slice(Math.min(a, b), Math.max(a, b) + 1).map((i) => i.id);
      return;
    } else {
      marked = [];
    }
    selected = item.id;
  }

  async function run(action: Promise<unknown>, done: string) {
    try {
      await action;
      say(done);
    } catch (e) {
      say(message(e));
    }
  }

  function keys(e: KeyboardEvent) {
    if (view !== "library" || e.defaultPrevented || onQuickOverlay(e)) return;
    const target = e.target as HTMLElement;
    if ((e.ctrlKey && e.key.toLowerCase() === "f") || (e.key === "/" && !target.closest("input"))) {
      e.preventDefault();
      searchInput?.focus();
      searchInput?.select();
      return;
    }
    if (target.closest("select, form, .actions, .toolbar, .sidebar, .bulk, .list-head button")) return;
    const index = items.findIndex((i) => i.id === selected);
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      const next = items[Math.min(items.length - 1, Math.max(0, index + (e.key === "ArrowDown" ? 1 : -1)))];
      if (next) selected = next.id;
    } else if (e.key === "Enter" && selected !== null) {
      e.preventDefault();
      run(api.copy(selected), "Copied to clipboard");
    } else if (e.ctrlKey && e.key.toLowerCase() === "p" && current) {
      e.preventDefault();
      run(api.pin(current.id, !current.pinned), current.pinned ? "Unpinned" : "Pinned");
    } else if (e.key === "Escape") {
      marked = [];
      comparing = null;
      search = "";
    }
  }

  const onQuickOverlay = (e: KeyboardEvent) => !!(e.target as HTMLElement).closest(".quick");

  function scroll(e: Event) {
    const el = e.currentTarget as HTMLElement;
    if (items.length >= limit && limit < 10_000 && el.scrollHeight - el.scrollTop - el.clientHeight < 200) limit += PAGE;
  }
</script>

<svelte:window onkeydown={keys} />

<div class="shell">
  <Sidebar bind:filter bind:view {collections} paused={settings.capture_paused} {onquick} onnotice={say} />

  {#if view === "settings"}
    <Settings {settings} onnotice={say} />
  {:else}
    <section class="list-column">
      <div class="list-head">
        <SearchBar bind:value={search} bind:input={searchInput} />
        <button class="btn" title="Change sort order" onclick={() => (oldest = !oldest)}>{oldest ? "Oldest" : "Newest"}</button>
      </div>
      {#if marked.length > 1}
        <div class="bulk">
          <span>{marked.length} selected</span>
          {#if comparable}<button class="btn primary" onclick={() => (comparing = [marked[0], marked[1]])}>Compare</button>{/if}
          <select aria-label="Move to collection" value="" onchange={(e) => e.currentTarget.value !== "" && run(api.setCollection(marked, Number(e.currentTarget.value) || null), "Moved")}>
            <option value="" disabled>Move to…</option>
            <option value="0">No collection</option>
            {#each collections as c}<option value={String(c.id)}>{c.name}</option>{/each}
          </select>
          <ConfirmButton confirmLabel="Delete {marked.length}?" onconfirm={() => run(api.remove(marked), "Deleted")}>Delete</ConfirmButton>
        </div>
      {/if}
      <div class="list" role="listbox" aria-label="Clipboard history" aria-multiselectable="true" onscroll={scroll}>
        {#each items as item (item.id)}
          <ClipboardItem
            {item}
            selected={item.id === selected}
            marked={marked.includes(item.id)}
            onclick={(e) => click(item, e)}
            ondblclick={() => run(api.copy(item.id), "Copied to clipboard")}
          />
        {:else}
          <div class="empty">
            {#if loading}Loading history…
            {:else if search || filter.kind || filter.pinned || filter.collection}No entries match.
            {:else}<strong>Nothing here yet</strong>Copy something with Ctrl+C and it will appear.{/if}
          </div>
        {/each}
      </div>
    </section>

    <main class="detail-column">
      {#if comparing}
        {#key comparing.join()}<CompareViewer ids={comparing} onclose={() => (comparing = null)} />{/key}
      {:else}
        <PreviewPanel item={current} {collections} onnotice={say} />
      {/if}
    </main>
  {/if}
  {#if notice}<div class="toast" role="status">{notice}</div>{/if}
</div>
