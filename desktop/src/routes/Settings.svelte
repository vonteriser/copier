<script lang="ts">
  import ConfirmButton from "../components/ConfirmButton.svelte";
  import { api } from "../lib/api";
  import { message } from "../lib/format";
  import type { Settings, Status } from "../lib/types";

  let { settings, onnotice }: { settings: Settings; onnotice: (t: string) => void } = $props();

  let status = $state<Status | null>(null);
  let recording = $state(false);

  const refresh = () => api.status().then((s) => (status = s), (e) => onnotice(message(e)));
  $effect(() => {
    refresh();
  });

  async function update(patch: Partial<Settings>) {
    try {
      await api.saveSettings({ ...$state.snapshot(settings), ...patch });
      onnotice("Saved");
    } catch (e) {
      onnotice(message(e));
    }
    refresh();
  }

  const number = (e: Event) => Math.max(0, Math.floor(Number((e.currentTarget as HTMLInputElement).value) || 0));

  function record(e: KeyboardEvent) {
    if (!recording) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return void (recording = false);
    const key = e.code.replace(/^Key|^Digit/, "");
    if (/^(Control|Shift|Alt|Meta)/.test(key)) return;
    const mods = [e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super"].filter(Boolean);
    if (!mods.some((m) => m !== "Shift")) return onnotice("Include Ctrl, Alt or the Windows key");
    recording = false;
    update({ shortcut: [...mods, key].join("+") });
  }

  async function autostart(enabled: boolean) {
    await api.setAutostart(enabled).catch((e) => onnotice(message(e)));
    refresh();
  }

  async function clear(keep: boolean) {
    try {
      const n = await api.clear(keep);
      onnotice(`Removed ${n} ${n === 1 ? "entry" : "entries"}`);
    } catch (e) {
      onnotice(message(e));
    }
    refresh();
  }
</script>

<main class="settings">
  <h1>Settings</h1>

  <h2>Quick Search</h2>
  <div class="setting">
    <div><strong>Global shortcut</strong><span>Opens Quick Search from any application.</span></div>
    <button class="btn" class:active={recording} onclick={() => (recording = true)} onkeydown={record} onblur={() => (recording = false)}>
      {recording ? "Press keys… (Esc cancels)" : settings.shortcut}
    </button>
  </div>
  {#if status?.shortcut_error}<p class="error">{status.shortcut_error}</p>{/if}

  <h2>Capture</h2>
  <label class="setting">
    <div><strong>Pause capture</strong><span>Nothing new is recorded while paused.</span></div>
    <input type="checkbox" checked={settings.capture_paused} onchange={(e) => update({ capture_paused: e.currentTarget.checked })} />
  </label>
  <label class="setting">
    <div><strong>Capture images</strong></div>
    <input type="checkbox" checked={settings.capture_images} onchange={(e) => update({ capture_images: e.currentTarget.checked })} />
  </label>
  <label class="setting">
    <div><strong>Capture copied files</strong><span>Stores their paths, not their contents.</span></div>
    <input type="checkbox" checked={settings.capture_files} onchange={(e) => update({ capture_files: e.currentTarget.checked })} />
  </label>
  <label class="setting">
    <div><strong>Largest text entry (MB)</strong></div>
    <input type="number" min="1" max="100" value={settings.max_text_mb} onchange={(e) => update({ max_text_mb: Math.min(100, Math.max(1, number(e))) })} />
  </label>

  <h2>Retention</h2>
  <label class="setting">
    <div><strong>Keep at most</strong><span>Entries; 0 means unlimited. Pinned and collected entries are always kept.</span></div>
    <input type="number" min="0" value={settings.max_items} onchange={(e) => update({ max_items: number(e) })} />
  </label>
  <label class="setting">
    <div><strong>Remove after (days unused)</strong><span>0 means never.</span></div>
    <input type="number" min="0" value={settings.max_age_days} onchange={(e) => update({ max_age_days: number(e) })} />
  </label>

  <h2>Application</h2>
  <label class="setting">
    <div><strong>Start when I sign in</strong></div>
    <input type="checkbox" checked={status?.autostart ?? false} onchange={(e) => autostart(e.currentTarget.checked)} />
  </label>
  <label class="setting">
    <div><strong>Keep running in the tray when closed</strong></div>
    <input type="checkbox" checked={settings.close_to_tray} onchange={(e) => update({ close_to_tray: e.currentTarget.checked })} />
  </label>
  <label class="setting">
    <div><strong>Theme</strong></div>
    <select value={settings.theme} onchange={(e) => update({ theme: e.currentTarget.value })}>
      <option value="dark">Dark</option>
      <option value="light">Light</option>
    </select>
  </label>

  <h2>Privacy and data</h2>
  <p class="note">
    History stays on this computer. COPIER has no account, cloud sync or telemetry. The database is not encrypted, so anyone with access to
    your Windows account can read it. Content that password managers mark as private is skipped.
  </p>
  <p class="note path">{status?.count ?? "…"} entries · {status?.data_dir ?? ""} · version {status?.version ?? ""}</p>
  <div class="danger-zone">
    <ConfirmButton confirmLabel="Click again to clear" onconfirm={() => clear(true)}>Clear unpinned history</ConfirmButton>
    <ConfirmButton confirmLabel="Click again to erase all" onconfirm={() => clear(false)}>Erase everything</ConfirmButton>
  </div>
</main>
