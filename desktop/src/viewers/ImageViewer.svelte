<script lang="ts">
  import { api } from "../lib/api";
  import { message } from "../lib/format";
  import type { Detail } from "../lib/types";

  let { detail }: { detail: Detail } = $props();

  let src = $state("");
  let error = $state("");
  let zoom = $state<"fit" | number>("fit");

  $effect(() => {
    const id = detail.id;
    let current = true;
    src = "";
    error = "";
    zoom = "fit";
    api.image(id, false).then(
      (s) => current && (src = s),
      (e) => current && (error = message(e)),
    );
    return () => (current = false);
  });

  const step = (factor: number) => (zoom = Math.min(8, Math.max(0.1, (zoom === "fit" ? 1 : zoom) * factor)));
</script>

<div class="toolbar">
  <button class="btn" class:active={zoom === "fit"} onclick={() => (zoom = "fit")}>Fit</button>
  <button class="btn" class:active={zoom === 1} onclick={() => (zoom = 1)}>100%</button>
  <button class="btn" aria-label="Zoom out" onclick={() => step(0.8)}>−</button>
  <button class="btn" aria-label="Zoom in" onclick={() => step(1.25)}>+</button>
  {#if zoom !== "fit"}<span class="note">{Math.round(zoom * 100)}%</span>{/if}
</div>
<div class="canvas" class:fit={zoom === "fit"}>
  {#if error}<p class="error">{error}</p>
  {:else if !src}<p class="note">Loading image…</p>
  {:else}<img {src} alt="Copied clipboard content" style:width={zoom === "fit" ? undefined : `${(detail.width ?? 0) * zoom}px`} />{/if}
</div>
