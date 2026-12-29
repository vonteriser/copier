<script lang="ts">
  import type { Snippet } from "svelte";

  let { onconfirm, confirmLabel = "Confirm", title, class: cls = "btn", children }: {
    onconfirm: () => void;
    confirmLabel?: string;
    title?: string;
    class?: string;
    children: Snippet;
  } = $props();

  let armed = $state(false);
  let timer: ReturnType<typeof setTimeout>;

  function click() {
    clearTimeout(timer);
    if (armed) {
      armed = false;
      onconfirm();
    } else {
      armed = true;
      timer = setTimeout(() => (armed = false), 3000);
    }
  }
</script>

<button class={cls} class:danger={armed} {title} onclick={click}>
  {#if armed}{confirmLabel}{:else}{@render children()}{/if}
</button>
