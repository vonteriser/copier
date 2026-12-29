<script lang="ts">
  import { thumbnail } from "../lib/api";
  import { meta } from "../lib/format";
  import type { Item } from "../lib/types";
  import Icon from "./Icon.svelte";

  let { item, selected, marked = false, onclick, ondblclick }: {
    item: Item;
    selected: boolean;
    marked?: boolean;
    onclick: (e: MouseEvent) => void;
    ondblclick: () => void;
  } = $props();

  let row: HTMLButtonElement;
  let src = $state("");

  // Thumbnails load only when the row actually scrolls into view.
  $effect(() => {
    if (item.kind !== "image") return;
    const id = item.id;
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return;
      observer.disconnect();
      thumbnail(id).then((s) => (src = s), () => {});
    });
    observer.observe(row);
    return () => observer.disconnect();
  });

  // Scroll only our own list: scrollIntoView would also scroll a page embedding the preview.
  $effect(() => {
    const list = row.parentElement;
    if (!selected || !list) return;
    const box = list.getBoundingClientRect();
    const own = row.getBoundingClientRect();
    if (own.top < box.top) list.scrollTop -= box.top - own.top;
    else if (own.bottom > box.bottom) list.scrollTop += own.bottom - box.bottom;
  });
</script>

<button bind:this={row} class="row" class:selected class:marked role="option" aria-selected={selected || marked} {onclick} {ondblclick} tabindex="-1">
  <span class="glyph kind-{item.kind}">
    {#if src}<img {src} alt="" />{:else}<Icon name={item.kind} />{/if}
  </span>
  <span class="body">
    <span class="preview" class:mono={item.kind === "code"}>{item.preview}</span>
    <span class="meta">{meta(item)}</span>
  </span>
  {#if item.pinned}<span class="pin" title="Pinned"><Icon name="pin" size={13} /></span>{/if}
</button>
