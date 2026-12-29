<script lang="ts">
  import Icon from "./Icon.svelte";

  let { value = $bindable(""), input = $bindable(), large = false, placeholder = "Search your clipboard" }: {
    value?: string;
    input?: HTMLInputElement;
    large?: boolean;
    placeholder?: string;
  } = $props();
</script>

<label class="search" class:large>
  <Icon name="search" size={large ? 20 : 16} />
  <input bind:this={input} bind:value {placeholder} type="text" spellcheck="false" autocomplete="off" aria-label="Search clipboard history" />
</label>
