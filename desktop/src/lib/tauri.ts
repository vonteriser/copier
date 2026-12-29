import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Backend } from "./types";

export const tauriBackend: Backend = {
  demo: false,
  list: (query) => invoke("list_items", { query }),
  get: (id) => invoke("get_item", { id }),
  image: (id, thumbnail) => invoke("image_data", { id, thumbnail }),
  copy: (id) => invoke("copy_item", { id }),
  remove: (ids) => invoke("delete_items", { ids }),
  pin: (id, pinned) => invoke("set_pinned", { id, pinned }),
  setKind: (id, kind) => invoke("set_kind", { id, kind }),
  collections: () => invoke("list_collections"),
  createCollection: (name) => invoke("create_collection", { name }),
  deleteCollection: (id) => invoke("delete_collection", { id }),
  setCollection: (ids, collectionId) => invoke("set_collection", { ids, collectionId }),
  diff: (oldId, newId) => invoke("diff_items", { oldId, newId }),
  exportImage: (id) => invoke("export_image", { id }),
  openLink: (id) => invoke("open_link", { id }),
  status: () => invoke("app_status"),
  setAutostart: (enabled) => invoke("set_autostart", { enabled }),
  getSettings: () => invoke("get_settings"),
  saveSettings: (settings) => invoke("save_settings", { settings }),
  clear: (keepProtected) => invoke("clear_history", { keepProtected }),
  hideQuick: () => invoke("hide_quick"),
  showLibrary: () => invoke("show_library"),
  on: (event, handler) => {
    const unlisten = listen(event, (e) => handler(e.payload));
    return () => void unlisten.then((f) => f());
  },
};
