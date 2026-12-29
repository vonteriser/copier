export type Kind = "text" | "image" | "code" | "link" | "audio" | "file_reference" | "unknown";

export interface Item {
  id: number;
  kind: Kind;
  language: string | null;
  preview: string;
  source_app: string | null;
  byte_size: number;
  width: number | null;
  height: number | null;
  pinned: boolean;
  collection_id: number | null;
  created_at: number;
  last_copied_at: number;
  copy_count: number;
}

export interface Detail extends Item {
  text: string;
  missing_files: string[];
}

export interface Collection {
  id: number;
  name: string;
  count: number;
}

export interface Query {
  text?: string;
  kind?: Kind | null;
  collection_id?: number | null;
  pinned_only?: boolean;
  oldest_first?: boolean;
  limit?: number;
  offset?: number;
}

export interface Settings {
  shortcut: string;
  max_items: number;
  max_age_days: number;
  capture_paused: boolean;
  capture_images: boolean;
  capture_files: boolean;
  max_text_mb: number;
  close_to_tray: boolean;
  theme: string;
}

export interface Status {
  count: number;
  data_dir: string;
  version: string;
  shortcut_error: string | null;
  autostart: boolean;
}

export interface DiffLine {
  tag: "same" | "add" | "remove";
  old_no: number | null;
  new_no: number | null;
  text: string;
}

export type BackendEvent = "history-changed" | "settings-changed" | "quick-shown" | "capture-error";

export interface Backend {
  demo: boolean;
  list(query: Query): Promise<Item[]>;
  get(id: number): Promise<Detail>;
  image(id: number, thumbnail: boolean): Promise<string>;
  copy(id: number): Promise<void>;
  remove(ids: number[]): Promise<void>;
  pin(id: number, pinned: boolean): Promise<void>;
  setKind(id: number, kind: Kind): Promise<void>;
  collections(): Promise<Collection[]>;
  createCollection(name: string): Promise<number>;
  deleteCollection(id: number): Promise<void>;
  setCollection(ids: number[], collectionId: number | null): Promise<void>;
  diff(oldId: number, newId: number): Promise<DiffLine[]>;
  exportImage(id: number): Promise<boolean>;
  openLink(id: number): Promise<void>;
  status(): Promise<Status>;
  setAutostart(enabled: boolean): Promise<void>;
  getSettings(): Promise<Settings>;
  saveSettings(settings: Settings): Promise<void>;
  clear(keepProtected: boolean): Promise<number>;
  hideQuick(): Promise<void>;
  showLibrary(): Promise<void>;
  on(event: BackendEvent, handler: (payload: unknown) => void): () => void;
}
