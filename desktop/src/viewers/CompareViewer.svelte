<script lang="ts">
  import { api } from "../lib/api";
  import { highlight } from "../lib/highlight";
  import { message, meta, size } from "../lib/format";
  import type { Detail, DiffLine } from "../lib/types";

  let { ids, onclose }: { ids: [number, number]; onclose: () => void } = $props();

  let sides = $state<Detail[]>([]);
  let lines = $state<DiffLine[]>([]);
  let images = $state<string[]>([]);
  let mode = $state<"split" | "unified">("split");
  let error = $state("");
  let notice = $state("");

  const isImage = $derived(sides[0]?.kind === "image");

  $effect(() => {
    const [a, b] = ids;
    (async () => {
      try {
        const loaded = await Promise.all([api.get(a), api.get(b)]);
        loaded.sort((x, y) => x.created_at - y.created_at);
        if (loaded[0].kind === "image") images = await Promise.all(loaded.map((d) => api.image(d.id, false)));
        else lines = await api.diff(loaded[0].id, loaded[1].id);
        sides = loaded;
      } catch (e) {
        error = message(e);
      }
    })();
  });

  // Pair each run of removals with the following additions for the split view.
  const rows = $derived.by(() => {
    const out: [DiffLine | null, DiffLine | null][] = [];
    let removed: DiffLine[] = [];
    let added: DiffLine[] = [];
    const flush = () => {
      for (let i = 0; i < Math.max(removed.length, added.length); i++) out.push([removed[i] ?? null, added[i] ?? null]);
      removed = [];
      added = [];
    };
    for (const l of lines) {
      if (l.tag === "remove") removed.push(l);
      else if (l.tag === "add") added.push(l);
      else {
        flush();
        out.push([l, l]);
      }
    }
    flush();
    return out;
  });

  const count = (tag: string) => lines.filter((l) => l.tag === tag).length;

  async function copy(id: number, label: string) {
    try {
      await api.copy(id);
      notice = `${label} copied`;
    } catch (e) {
      notice = message(e);
    }
  }
</script>

<section class="compare">
  <header class="toolbar">
    <strong>Compare</strong>
    {#if sides.length && !isImage}
      <button class="btn" class:active={mode === "split"} onclick={() => (mode = "split")}>Side by side</button>
      <button class="btn" class:active={mode === "unified"} onclick={() => (mode = "unified")}>Unified</button>
      <span class="added">+{count("add")}</span><span class="removed">−{count("remove")}</span>
    {/if}
    <span class="grow note">{notice}</span>
    {#if sides.length}
      <button class="btn" onclick={() => copy(sides[0].id, "Older")}>Copy older</button>
      <button class="btn" onclick={() => copy(sides[1].id, "Newer")}>Copy newer</button>
    {/if}
    <button class="btn" onclick={onclose}>Close</button>
  </header>

  {#if error}<p class="error">{error}</p>
  {:else if !sides.length}<p class="note">Comparing…</p>
  {:else if isImage}
    <div class="pair">
      {#each sides as side, i}
        <figure>
          <img src={images[i]} alt={i === 0 ? "Older" : "Newer"} />
          <figcaption>{i === 0 ? "Older" : "Newer"} · {side.width} × {side.height} · {size(side.byte_size)} · {meta(side)}</figcaption>
        </figure>
      {/each}
    </div>
    <p class="note">
      {sides[0].width === sides[1].width && sides[0].height === sides[1].height ? "Same dimensions." : "Dimensions differ."}
    </p>
  {:else if mode === "unified"}
    <div class="diff unified">
      {#each lines as l}
        <div class="dl {l.tag}">
          <span class="no">{l.old_no ?? ""}</span><span class="no">{l.new_no ?? ""}</span>
          <span class="sign">{l.tag === "add" ? "+" : l.tag === "remove" ? "−" : " "}</span>
          <code>{@html highlight(l.text, sides[1].language)}</code>
        </div>
      {/each}
    </div>
  {:else}
    <div class="diff split">
      {#each rows as [left, right]}
        <div class="dl {left ? left.tag : 'empty'}">
          <span class="no">{left?.old_no ?? ""}</span><code>{@html left ? highlight(left.text, sides[0].language) : ""}</code>
        </div>
        <div class="dl {right ? right.tag : 'empty'}">
          <span class="no">{right?.new_no ?? ""}</span><code>{@html right ? highlight(right.text, sides[1].language) : ""}</code>
        </div>
      {/each}
    </div>
  {/if}
</section>
