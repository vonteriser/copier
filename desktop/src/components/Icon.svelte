<script lang="ts">
  let { name, size = 16 }: { name: string; size?: number } = $props();
  const paths: Record<string, string> = {
    all: "M4 6h16M4 12h16M4 18h10",
    text: "M5 6h14M12 6v13M9 19h6",
    image: "M4 5h16v14H4zM4 16l5-5 4 4 3-3 4 4M15.5 9h.01",
    code: "M8 7l-5 5 5 5M16 7l5 5-5 5M14 5l-4 14",
    link: "M10 14a4 4 0 005.7 0l3-3a4 4 0 00-5.7-5.7l-1 1M14 10a4 4 0 00-5.7 0l-3 3a4 4 0 005.700 5.700l1-1",
    audio: "M4 10v4M8 6v12M12 3v18M16 7v10M20 10v4",
    file_reference: "M7 3h7l5 5v13H7zM14 3v5h5",
    unknown: "M9 9a3 3 0 115 2c-1.500 1-2 1.500-2 3M12 18h.01",
    pin: "M9 3h6l-1 6 4 4H6l4-4zM12 13v8",
    search: "M11 4a7 7 0 100 14 7 7 0 000-14zM16 16l4 4",
    settings: "M4 7h10M18 7h2M4 17h4M12 17h8M16 5v4M10 15v4",
    copy: "M9 9h11v11H9zM5 15H4V4h11v1",
    trash: "M4 7h16M10 4h4M6 7l1 13h10l1-13",
    folder: "M3 6h6l2 2h10v11H3z",
    plus: "M12 5v14M5 12h14",
    close: "M6 6l12 12M18 6L6 18",
    pause: "M9 5v14M15 5v14",
  };
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={paths[name] ?? paths.unknown} />
</svg>
