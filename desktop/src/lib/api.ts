import type { Backend } from "./types";

// The demo backend is only bundled into the website preview.
export const api: Backend =
  import.meta.env.MODE === "demo" ? (await import("./demo")).demoBackend : (await import("./tauri")).tauriBackend;

const thumbs = new Map<number, Promise<string>>();

/** Small LRU so scrolling does not re-read thumbnails, without keeping them all. */
export function thumbnail(id: number): Promise<string> {
  let t = thumbs.get(id);
  if (t) thumbs.delete(id);
  else {
    t = api.image(id, true);
    t.catch(() => thumbs.delete(id));
  }
  thumbs.set(id, t);
  if (thumbs.size > 150) thumbs.delete(thumbs.keys().next().value!);
  return t;
}
