<script lang="ts">
  import { api } from "../lib/api";
  import { KINDS, message } from "../lib/format";
  import type { Collection, Kind } from "../lib/types";
  import ConfirmButton from "./ConfirmButton.svelte";
  import Icon from "./Icon.svelte";

  export type Filter = { kind: Kind | null; collection: number | null; pinned: boolean };

  let { filter = $bindable(), view = $bindable(), collections, paused, onquick, onnotice }: {
    filter: Filter;
    view: "library" | "settings";
    collections: Collection[];
    paused: boolean;
    onquick?: () => void;
    onnotice: (t: string) => void;
  } = $props();

  let adding = $state(false);
  let name = $state("");

  function choose(next: Partial<Filter>) {
    filter = { kind: null, collection: null, pinned: false, ...next };
    view = "library";
  }

  async function create(e: SubmitEvent) {
    e.preventDefault();
    try {
      await api.createCollection(name);
      name = "";
      adding = false;
    } catch (err) {
      onnotice(message(err));
    }
  }

  async function remove(id: number) {
    await api.deleteCollection(id).catch((e) => onnotice(message(e)));
    if (filter.collection === id) choose({});
  }

  const active = (f: Partial<Filter>) =>
    view === "library" && filter.kind === (f.kind ?? null) && filter.collection === (f.collection ?? null) && filter.pinned === !!f.pinned;
</script>

<nav class="sidebar">
  <div class="brand"><span class="mark"></span>COPIER</div>
  {#if paused}<div class="paused"><Icon name="pause" size={13} /> Capture paused</div>{/if}

  <button class="nav" class:active={active({})} onclick={() => choose({})}><Icon name="all" /> All</button>
  <button class="nav" class:active={active({ pinned: true })} onclick={() => choose({ pinned: true })}><Icon name="pin" /> Pinned</button>

  <h2>Types</h2>
  {#each KINDS as k}
    <button class="nav" class:active={active({ kind: k.kind })} onclick={() => choose({ kind: k.kind })}><Icon name={k.kind} /> {k.plural}</button>
  {/each}

  <h2>Collections <button class="icon" aria-label="New collection" onclick={() => (adding = !adding)}><Icon name="plus" size={13} /></button></h2>
  {#if adding}
    <form onsubmit={create}>
      <!-- svelte-ignore a11y_autofocus -->
      <input bind:value={name} placeholder="Name, then Enter" maxlength="60" autofocus />
    </form>
  {/if}
  {#each collections as c (c.id)}
    <div class="collection">
      <button class="nav" class:active={active({ collection: c.id })} onclick={() => choose({ collection: c.id })}>
        <Icon name="folder" /> <span class="grow">{c.name}</span> <span class="count">{c.count}</span>
      </button>
      <ConfirmButton class="icon" confirmLabel="Remove?" title="Remove collection (entries are kept)" onconfirm={() => remove(c.id)}><Icon name="close" size={12} /></ConfirmButton>
    </div>
  {/each}

  <div class="grow"></div>
  {#if onquick}<button class="nav" onclick={onquick}><Icon name="search" /> Quick Search</button>{/if}
  <button class="nav" class:active={view === "settings"} onclick={() => (view = "settings")}><Icon name="settings" /> Settings</button>
</nav>
