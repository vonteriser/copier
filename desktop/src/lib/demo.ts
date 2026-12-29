// In-memory stand-in for the Rust backend, used only by the website preview.
// Nothing here is persisted or sent anywhere.
import type { Backend, BackendEvent, Detail, DiffLine, Kind, Settings } from "./types";

const now = Date.now();
let nextId = 1;
const listeners = new Map<BackendEvent, Set<(p: unknown) => void>>();
const emit = (e: BackendEvent, p?: unknown) => listeners.get(e)?.forEach((f) => f(p));

const picture = (() => {
  const c = document.createElement("canvas");
  c.width = 640;
  c.height = 400;
  const g = c.getContext("2d")!;
  g.fillStyle = "#1c2430";
  g.fillRect(0, 0, 640, 400);
  g.fillStyle = "#c6f36b";
  g.beginPath();
  g.arc(470, 120, 56, 0, Math.PI * 2);
  g.fill();
  for (const [y, color] of [[260, "#3d5a73"], [310, "#2c4054"]] as const) {
    g.fillStyle = color;
    g.beginPath();
    g.moveTo(0, y + 60);
    g.lineTo(180, y - 90);
    g.lineTo(360, y + 40);
    g.lineTo(500, y - 40);
    g.lineTo(640, y + 50);
    g.lineTo(640, 400);
    g.lineTo(0, 400);
    g.fill();
  }
  return c.toDataURL("image/png");
})();

function make(kind: Kind, text: string, minutesAgo: number, source: string, extra: Partial<Detail> = {}): Detail {
  const t = now - minutesAgo * 60_000;
  return {
    id: nextId++,
    kind,
    text,
    preview: text.trimStart().slice(0, 300),
    language: null,
    source_app: source,
    byte_size: new Blob([text]).size,
    width: null,
    height: null,
    pinned: false,
    collection_id: null,
    created_at: t,
    last_copied_at: t,
    copy_count: 1,
    missing_files: [],
    ...extra,
  };
}

let items: Detail[] = [
  make("text", "Release checklist: bump the version, run the tests, write the notes, tag the build.", 2, "notepad", { pinned: true }),
  make("code", "fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}\n\nfn main() {\n    println!(\"{}\", greet(\"world\"));\n}", 6, "Code", { language: "rust" }),
  make("code", "fn greet(name: &str) -> String {\n    let name = name.trim();\n    format!(\"Hi, {name}!\")\n}\n\nfn main() {\n    println!(\"{}\", greet(\"COPIER\"));\n}", 4, "Code", { language: "rust" }),
  make("link", "https://v2.tauri.app/start/", 15, "msedge"),
  make("image", "", 31, "SnippingTool", { preview: "Image 640 × 400", width: 640, height: 400, byte_size: 18_240 }),
  make("audio", "C:\\Users\\you\\Music\\interview-take-2.wav", 58, "explorer", { preview: "interview-take-2.wav", byte_size: 4_812_330 }),
  make("code", "SELECT kind, COUNT(*) FROM items\nGROUP BY kind\nORDER BY 2 DESC;", 180, "DBeaver", { language: "sql" }),
  make("text", "14 Harbour Lane, Flat 3\nBristol BS1 4QA", 1500, "OUTLOOK"),
  make("file_reference", "C:\\Users\\you\\Documents\\budget.xlsx\nC:\\Users\\you\\Documents\\notes.docx", 2900, "explorer", { preview: "budget.xlsx, notes.docx", byte_size: 88_100 }),
];

let collections: { id: number; name: string }[] = [{ id: 1, name: "Work" }];
items[0].collection_id = 1;

let settings: Settings = {
  shortcut: "Alt+Shift+V",
  max_items: 5000,
  max_age_days: 0,
  capture_paused: false,
  capture_images: true,
  capture_files: true,
  max_text_mb: 5,
  close_to_tray: true,
  theme: "dark",
};

const find = (id: number) => {
  const item = items.find((i) => i.id === id);
  if (!item) throw new Error("that item no longer exists");
  return item;
};
const changed = () => emit("history-changed");

/** Simple LCS line diff; the desktop app uses Myers in Rust. */
function lineDiff(a: string[], b: string[]): DiffLine[] {
  const m = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i--)
    for (let j = b.length - 1; j >= 0; j--)
      m[i][j] = a[i] === b[j] ? m[i + 1][j + 1] + 1 : Math.max(m[i + 1][j], m[i][j + 1]);
  const out: DiffLine[] = [];
  for (let i = 0, j = 0; i < a.length || j < b.length; ) {
    if (i < a.length && j < b.length && a[i] === b[j]) {
      out.push({ tag: "same", old_no: i + 1, new_no: j + 1, text: a[i] });
      i++;
      j++;
    } else if (i < a.length && (j >= b.length || m[i + 1][j] >= m[i][j + 1])) {
      out.push({ tag: "remove", old_no: i + 1, new_no: null, text: a[i++] });
    } else {
      out.push({ tag: "add", old_no: null, new_no: j + 1, text: b[j++] });
    }
  }
  return out;
}

// Pasting into the preview imitates a capture.
window.addEventListener("paste", (e) => {
  if ((e.target as HTMLElement).closest("input, textarea")) return;
  const text = e.clipboardData?.getData("text/plain");
  if (!text?.trim() || settings.capture_paused) return;
  const link = /^(https?:\/\/|www\.)\S+$/i.test(text.trim());
  items.unshift(make(link ? "link" : "text", text, 0, "browser", { last_copied_at: Date.now(), created_at: Date.now() }));
  changed();
});

export const demoBackend: Backend = {
  demo: true,
  async list(q) {
    const terms = (q.text ?? "").toLowerCase().split(/\s+/).filter(Boolean);
    const name = (id: number | null) => collections.find((c) => c.id === id)?.name ?? "";
    return items
      .filter(
        (i) =>
          (!q.kind || i.kind === q.kind) &&
          (!q.pinned_only || i.pinned) &&
          (!q.collection_id || i.collection_id === q.collection_id) &&
          terms.every((t) =>
            [i.text, i.kind, i.language ?? "", i.source_app ?? "", name(i.collection_id)].some((s) => s.toLowerCase().includes(t)),
          ),
      )
      .sort((a, b) => (q.oldest_first ? 1 : -1) * (a.last_copied_at - b.last_copied_at))
      .slice(q.offset ?? 0, (q.offset ?? 0) + (q.limit ?? 100));
  },
  get: async (id) => ({ ...find(id) }),
  image: async () => picture,
  async copy(id) {
    const item = find(id);
    if (item.kind === "image") {
      const blob = await (await fetch(picture)).blob();
      await navigator.clipboard.write([new ClipboardItem({ "image/png": blob })]);
    } else await navigator.clipboard.writeText(item.text);
    item.last_copied_at = Date.now();
    changed();
  },
  async remove(ids) {
    items = items.filter((i) => !ids.includes(i.id));
    changed();
  },
  async pin(id, pinned) {
    find(id).pinned = pinned;
    changed();
  },
  async setKind(id, kind) {
    Object.assign(find(id), { kind, language: null });
    changed();
  },
  collections: async () => collections.map((c) => ({ ...c, count: items.filter((i) => i.collection_id === c.id).length })),
  async createCollection(n) {
    if (!n.trim() || collections.some((c) => c.name.toLowerCase() === n.trim().toLowerCase()))
      throw new Error("choose a new, non-empty name");
    const id = nextId++;
    collections.push({ id, name: n.trim() });
    changed();
    return id;
  },
  async deleteCollection(id) {
    collections = collections.filter((c) => c.id !== id);
    items.forEach((i) => i.collection_id === id && (i.collection_id = null));
    changed();
  },
  async setCollection(ids, c) {
    items.forEach((i) => ids.includes(i.id) && (i.collection_id = c));
    changed();
  },
  diff: async (a, b) => lineDiff(find(a).text.split(/\r?\n/), find(b).text.split(/\r?\n/)),
  async exportImage() {
    const a = Object.assign(document.createElement("a"), { href: picture, download: "copier.png" });
    a.click();
    return true;
  },
  async openLink(id) {
    const url = find(id).text.trim();
    if (/^https?:\/\//i.test(url)) window.open(url, "_blank", "noopener,noreferrer");
  },
  status: async () => ({
    count: items.length,
    data_dir: "Browser preview: held in memory and lost on reload",
    version: "0.1.0",
    shortcut_error: null,
    autostart: false,
  }),
  setAutostart: async () => {
    throw new Error("Not available in the browser preview.");
  },
  getSettings: async () => ({ ...settings }),
  async saveSettings(s) {
    settings = { ...s };
    emit("settings-changed", settings);
  },
  async clear(keep) {
    const before = items.length;
    items = keep ? items.filter((i) => i.pinned || i.collection_id) : [];
    changed();
    return before - items.length;
  },
  hideQuick: async () => emit("quick-shown", false),
  showLibrary: async () => emit("quick-shown", false),
  on(event, handler) {
    if (!listeners.has(event)) listeners.set(event, new Set());
    listeners.get(event)!.add(handler);
    return () => void listeners.get(event)!.delete(handler);
  },
};
