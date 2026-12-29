import type { Item, Kind } from "./types";

export const KINDS: { kind: Kind; label: string; plural: string }[] = [
  { kind: "text", label: "Text", plural: "Text" },
  { kind: "image", label: "Image", plural: "Images" },
  { kind: "code", label: "Code", plural: "Code" },
  { kind: "link", label: "Link", plural: "Links" },
  { kind: "audio", label: "Audio", plural: "Audio" },
  { kind: "file_reference", label: "Files", plural: "Files" },
];

export const kindLabel = (k: Kind) => KINDS.find((x) => x.kind === k)?.label ?? "Unknown";

export function ago(ms: number): string {
  const s = Math.max(0, (Date.now() - ms) / 1000);
  if (s < 45) return "now";
  if (s < 3600) return `${Math.max(1, Math.round(s / 60))}m ago`;
  if (s < 86400) return `${Math.round(s / 3600)}h ago`;
  if (s < 7 * 86400) return `${Math.round(s / 86400)}d ago`;
  return new Date(ms).toLocaleDateString();
}

export function size(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / 1024 / 1024).toFixed(1)} MB`;
}

export const meta = (i: Item) =>
  [i.kind === "code" && i.language && i.language !== "plaintext" ? i.language : kindLabel(i.kind), ago(i.last_copied_at), i.source_app]
    .filter(Boolean)
    .join(" · ");

export const message = (e: unknown) => (e instanceof Error ? e.message : String(e));
