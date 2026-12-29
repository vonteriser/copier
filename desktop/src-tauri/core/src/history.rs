//! SQLite history, managed blob storage, search, retention and cleanup.
use crate::content_type::{detect_files, detect_text, Kind};
use crate::settings::Settings;
use rusqlite::{params, params_from_iter, types::Value, Connection, ErrorCode, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug)]
pub enum Error {
    Db(rusqlite::Error),
    Io(std::io::Error),
    Image(image::ImageError),
    NotFound,
    Invalid(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Db(e) => write!(f, "database error: {e}"),
            Error::Io(e) => write!(f, "file error: {e}"),
            Error::Image(e) => write!(f, "image error: {e}"),
            Error::NotFound => write!(f, "that item no longer exists"),
            Error::Invalid(m) => write!(f, "{m}"),
        }
    }
}
impl std::error::Error for Error {}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
impl From<image::ImageError> for Error {
    fn from(e: image::ImageError) -> Self {
        Error::Image(e)
    }
}
pub type Result<T> = std::result::Result<T, Error>;

/// Raw content as read from the clipboard.
pub enum Capture {
    Text(String),
    Image { width: u32, height: u32, rgba: Vec<u8> },
    Files(Vec<PathBuf>),
}

/// A capture that has been classified, hashed and encoded. Preparing is the
/// expensive part and needs no database access, so callers do it unlocked.
pub struct Prepared {
    kind: Kind,
    language: Option<&'static str>,
    hash: String,
    text: String,
    preview: String,
    byte_size: i64,
    width: Option<u32>,
    height: Option<u32>,
    png: Option<Vec<u8>>,
    thumb: Option<Vec<u8>>,
}

const PREVIEW_CHARS: usize = 300;
const THUMB_SIZE: u32 = 320;

fn hex_hash(parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for p in parts {
        h.update(p);
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn encode_png(img: &image::RgbaImage) -> Result<Vec<u8>> {
    let mut out = std::io::Cursor::new(Vec::new());
    img.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}

fn preview_of(text: &str) -> String {
    text.trim_start().chars().take(PREVIEW_CHARS).collect()
}

/// Returns `None` for captures not worth keeping (empty or whitespace only).
pub fn prepare(capture: Capture) -> Result<Option<Prepared>> {
    Ok(match capture {
        Capture::Text(text) => {
            if text.trim().is_empty() {
                return Ok(None);
            }
            let d = detect_text(&text);
            Some(Prepared {
                kind: d.kind,
                language: d.language,
                hash: hex_hash(&[b"text\0", text.as_bytes()]),
                preview: preview_of(&text),
                byte_size: text.len() as i64,
                width: None,
                height: None,
                png: None,
                thumb: None,
                text,
            })
        }
        Capture::Image { width, height, rgba } => {
            if width == 0 || height == 0 {
                return Ok(None);
            }
            let hash = hex_hash(&[b"image\0", &width.to_le_bytes(), &height.to_le_bytes(), &rgba]);
            let img = image::RgbaImage::from_raw(width, height, rgba)
                .ok_or_else(|| Error::Invalid("clipboard image has an unexpected size".into()))?;
            let png = encode_png(&img)?;
            let scale = (THUMB_SIZE as f32 / width.max(height) as f32).min(1.0);
            let tw = ((width as f32 * scale) as u32).max(1);
            let th = ((height as f32 * scale) as u32).max(1);
            let thumb = encode_png(&image::imageops::thumbnail(&img, tw, th))?;
            Some(Prepared {
                kind: Kind::Image,
                language: None,
                hash,
                text: String::new(),
                preview: format!("Image {width} × {height}"),
                byte_size: png.len() as i64,
                width: Some(width),
                height: Some(height),
                png: Some(png),
                thumb: Some(thumb),
            })
        }
        Capture::Files(paths) => {
            if paths.is_empty() {
                return Ok(None);
            }
            let text = paths.iter().map(|p| p.to_string_lossy()).collect::<Vec<_>>().join("\n");
            let names = paths
                .iter()
                .map(|p| p.file_name().unwrap_or(p.as_os_str()).to_string_lossy())
                .collect::<Vec<_>>()
                .join(", ");
            let byte_size = paths.iter().filter_map(|p| fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len() as i64).sum();
            Some(Prepared {
                kind: detect_files(&paths),
                language: None,
                hash: hex_hash(&[b"files\0", text.as_bytes()]),
                preview: preview_of(&names),
                byte_size,
                width: None,
                height: None,
                png: None,
                thumb: None,
                text,
            })
        }
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct Item {
    pub id: i64,
    pub kind: Kind,
    pub language: Option<String>,
    pub preview: String,
    pub source_app: Option<String>,
    pub byte_size: i64,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub pinned: bool,
    pub collection_id: Option<i64>,
    pub created_at: i64,
    pub last_copied_at: i64,
    pub copy_count: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ItemDetail {
    #[serde(flatten)]
    pub item: Item,
    /// Full original text, or newline-separated paths for file references.
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Collection {
    pub id: i64,
    pub name: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct Query {
    pub text: String,
    pub kind: Option<Kind>,
    pub collection_id: Option<i64>,
    pub pinned_only: bool,
    pub oldest_first: bool,
    pub limit: Option<u32>,
    pub offset: u32,
}

const COLUMNS: &str = "i.id, i.kind, i.language, i.preview, i.source_app, i.byte_size, i.width, i.height, \
                       i.pinned, i.collection_id, i.created_at, i.last_copied_at, i.copy_count";

fn row_to_item(r: &rusqlite::Row) -> rusqlite::Result<Item> {
    Ok(Item {
        id: r.get(0)?,
        kind: Kind::parse(&r.get::<_, String>(1)?),
        language: r.get(2)?,
        preview: r.get(3)?,
        source_app: r.get(4)?,
        byte_size: r.get(5)?,
        width: r.get(6)?,
        height: r.get(7)?,
        pinned: r.get(8)?,
        collection_id: r.get(9)?,
        created_at: r.get(10)?,
        last_copied_at: r.get(11)?,
        copy_count: r.get(12)?,
    })
}

fn like_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

fn now_ms() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0)
}

/// Append-only list of schema migrations; index + 1 is the schema version.
const MIGRATIONS: &[&str] = &["
CREATE TABLE collections (id INTEGER PRIMARY KEY, name TEXT NOT NULL UNIQUE COLLATE NOCASE);
CREATE TABLE items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    kind TEXT NOT NULL,
    language TEXT,
    hash TEXT NOT NULL UNIQUE,
    text TEXT NOT NULL,
    preview TEXT NOT NULL,
    source_app TEXT,
    byte_size INTEGER NOT NULL,
    width INTEGER,
    height INTEGER,
    pinned INTEGER NOT NULL DEFAULT 0,
    collection_id INTEGER REFERENCES collections(id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    last_copied_at INTEGER NOT NULL,
    copy_count INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX items_recent ON items(last_copied_at DESC);
CREATE INDEX items_kind ON items(kind, last_copied_at DESC);
CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE VIRTUAL TABLE items_fts USING fts5(text, content='items', content_rowid='id', tokenize='trigram');
INSERT INTO items_fts(items_fts, rank) VALUES('secure-delete', 1);
CREATE TRIGGER items_ai AFTER INSERT ON items BEGIN
    INSERT INTO items_fts(rowid, text) VALUES (new.id, new.text);
END;
CREATE TRIGGER items_ad AFTER DELETE ON items BEGIN
    INSERT INTO items_fts(items_fts, rowid, text) VALUES ('delete', old.id, old.text);
END;
"];

pub struct Store {
    conn: Connection,
    root: PathBuf,
}

impl Store {
    /// Opens (or creates) the history in `root`. A corrupt database is moved
    /// aside, never deleted, and a fresh one is started.
    pub fn open(root: impl AsRef<Path>) -> Result<Store> {
        let root = root.as_ref().to_path_buf();
        fs::create_dir_all(root.join("blobs/images"))?;
        fs::create_dir_all(root.join("thumbnails"))?;
        let db = root.join("copier.db");
        let conn = match Self::connect(&db) {
            Ok(c) => c,
            Err(Error::Db(rusqlite::Error::SqliteFailure(e, _)))
                if matches!(e.code, ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) =>
            {
                let aside = root.join(format!("copier.db.corrupt-{}", now_ms()));
                fs::rename(&db, aside)?;
                let _ = fs::remove_file(root.join("copier.db-wal"));
                let _ = fs::remove_file(root.join("copier.db-shm"));
                Self::connect(&db)?
            }
            Err(e) => return Err(e),
        };
        Ok(Store { conn, root })
    }

    fn connect(path: &Path) -> Result<Connection> {
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(3))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;",
        )?;
        let version: usize = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version > MIGRATIONS.len() {
            return Err(Error::Invalid("this history was created by a newer version of COPIER".into()));
        }
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
            let tx = conn.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i + 1)?;
            tx.commit()?;
        }
        Ok(conn)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn image_path(&self, hash: &str) -> PathBuf {
        self.root.join("blobs/images").join(format!("{hash}.png"))
    }

    fn thumb_path(&self, hash: &str) -> PathBuf {
        self.root.join("thumbnails").join(format!("{hash}.png"))
    }

    /// Strictly increasing, so ordering survives same-millisecond copies.
    fn next_timestamp(&self) -> Result<i64> {
        let last: Option<i64> = self.conn.query_row("SELECT MAX(last_copied_at) FROM items", [], |r| r.get(0))?;
        Ok(now_ms().max(last.unwrap_or(0) + 1))
    }

    /// Stores a capture. Copying identical content again moves the existing
    /// entry to the top instead of creating a duplicate.
    pub fn insert(&self, p: Prepared, source_app: Option<&str>) -> Result<i64> {
        let ts = self.next_timestamp()?;
        let existing: Option<i64> = self
            .conn
            .query_row("SELECT id FROM items WHERE hash = ?1", [&p.hash], |r| r.get(0))
            .optional()?;
        if let Some(id) = existing {
            self.conn.execute(
                "UPDATE items SET last_copied_at = ?1, copy_count = copy_count + 1, \
                 source_app = COALESCE(?2, source_app) WHERE id = ?3",
                params![ts, source_app, id],
            )?;
            return Ok(id);
        }
        // Blobs are written before the row: a crash leaves an orphan (cleaned
        // at startup), never a row pointing at a missing file.
        if let (Some(png), Some(thumb)) = (&p.png, &p.thumb) {
            write_atomic(&self.image_path(&p.hash), png)?;
            write_atomic(&self.thumb_path(&p.hash), thumb)?;
        }
        self.conn.execute(
            "INSERT INTO items (kind, language, hash, text, preview, source_app, byte_size, width, height, created_at, last_copied_at) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?10)",
            params![p.kind.as_str(), p.language, p.hash, p.text, p.preview, source_app, p.byte_size, p.width, p.height, ts],
        )?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Convenience used by tests and simple callers.
    pub fn capture(&self, capture: Capture) -> Result<Option<i64>> {
        prepare(capture)?.map(|p| self.insert(p, None)).transpose()
    }

    /// Search and browse. Every word must match content, collection, source
    /// application, language or type. Exact and prefix matches rank first,
    /// then pinned, then most recent.
    pub fn list(&self, q: &Query) -> Result<Vec<Item>> {
        let mut wheres: Vec<String> = Vec::new();
        let mut args: Vec<Value> = Vec::new();
        for term in q.text.split_whitespace().take(8) {
            let like = format!("%{}%", like_escape(term));
            // The trigram index needs three characters; shorter terms scan.
            let content = if term.chars().count() >= 3 {
                args.push(format!("\"{}\"", term.replace('"', "\"\"")).into());
                "i.id IN (SELECT rowid FROM items_fts WHERE items_fts MATCH ?)"
            } else {
                args.push(like.clone().into());
                "i.text LIKE ? ESCAPE '\\'"
            };
            wheres.push(format!(
                "({content} OR c.name LIKE ? ESCAPE '\\' OR i.source_app LIKE ? ESCAPE '\\' \
                 OR i.language LIKE ? ESCAPE '\\' OR i.kind LIKE ? ESCAPE '\\')"
            ));
            args.extend(std::iter::repeat_n(Value::from(like), 4));
        }
        if let Some(k) = q.kind {
            wheres.push("i.kind = ?".into());
            args.push(k.as_str().to_string().into());
        }
        if let Some(c) = q.collection_id {
            wheres.push("i.collection_id = ?".into());
            args.push(c.into());
        }
        if q.pinned_only {
            wheres.push("i.pinned = 1".into());
        }
        let mut sql = format!("SELECT {COLUMNS} FROM items i LEFT JOIN collections c ON c.id = i.collection_id");
        if !wheres.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&wheres.join(" AND "));
        }
        let direction = if q.oldest_first { "ASC" } else { "DESC" };
        let phrase = q.text.trim().to_lowercase();
        if phrase.is_empty() {
            sql.push_str(&format!(" ORDER BY i.last_copied_at {direction}"));
        } else {
            let escaped = like_escape(&phrase);
            sql.push_str(&format!(
                " ORDER BY (i.text LIKE ? ESCAPE '\\') DESC, (i.text LIKE ? ESCAPE '\\') DESC, \
                 i.pinned DESC, i.last_copied_at {direction}"
            ));
            args.push(escaped.clone().into());
            args.push(format!("{escaped}%").into());
        }
        sql.push_str(" LIMIT ? OFFSET ?");
        args.push(i64::from(q.limit.unwrap_or(100).min(10_000)).into());
        args.push(i64::from(q.offset).into());

        let mut stmt = self.conn.prepare_cached(&sql)?;
        let rows = stmt.query_map(params_from_iter(args), row_to_item)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn get(&self, id: i64) -> Result<ItemDetail> {
        self.conn
            .query_row(&format!("SELECT {COLUMNS}, i.text FROM items i WHERE i.id = ?1"), [id], |r| {
                Ok(ItemDetail { item: row_to_item(r)?, text: r.get(13)? })
            })
            .optional()?
            .ok_or(Error::NotFound)
    }

    /// PNG bytes of a stored image, original or thumbnail.
    pub fn image_bytes(&self, id: i64, thumbnail: bool) -> Result<Vec<u8>> {
        let hash: String = self
            .conn
            .query_row("SELECT hash FROM items WHERE id = ?1 AND kind = 'image'", [id], |r| r.get(0))
            .optional()?
            .ok_or(Error::NotFound)?;
        let path = if thumbnail { self.thumb_path(&hash) } else { self.image_path(&hash) };
        Ok(fs::read(path)?)
    }

    /// Marks an entry as just used.
    pub fn touch(&self, id: i64) -> Result<()> {
        let ts = self.next_timestamp()?;
        self.conn.execute("UPDATE items SET last_copied_at = ?1 WHERE id = ?2", params![ts, id])?;
        Ok(())
    }

    pub fn set_pinned(&self, id: i64, pinned: bool) -> Result<()> {
        self.conn.execute("UPDATE items SET pinned = ?1 WHERE id = ?2", params![pinned, id])?;
        Ok(())
    }

    /// Lets the user correct text/code classification.
    pub fn set_kind(&self, id: i64, kind: Kind) -> Result<()> {
        if !matches!(kind, Kind::Text | Kind::Code) {
            return Err(Error::Invalid("only text and code can be swapped".into()));
        }
        self.conn.execute(
            "UPDATE items SET kind = ?1, language = NULL WHERE id = ?2 AND kind IN ('text','code','link')",
            params![kind.as_str(), id],
        )?;
        Ok(())
    }

    pub fn collections(&self) -> Result<Vec<Collection>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT c.id, c.name, COUNT(i.id) FROM collections c LEFT JOIN items i ON i.collection_id = c.id \
             GROUP BY c.id ORDER BY c.name",
        )?;
        let rows = stmt.query_map([], |r| Ok(Collection { id: r.get(0)?, name: r.get(1)?, count: r.get(2)? }))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_collection(&self, name: &str) -> Result<i64> {
        let name = name.trim();
        if name.is_empty() || name.chars().count() > 60 {
            return Err(Error::Invalid("collection names need 1 to 60 characters".into()));
        }
        match self.conn.execute("INSERT INTO collections (name) VALUES (?1)", [name]) {
            Ok(_) => Ok(self.conn.last_insert_rowid()),
            Err(rusqlite::Error::SqliteFailure(e, _)) if e.code == ErrorCode::ConstraintViolation => {
                Err(Error::Invalid("a collection with that name already exists".into()))
            }
            Err(e) => Err(e.into()),
        }
    }

    /// Deletes the collection only; its entries stay in history.
    pub fn delete_collection(&self, id: i64) -> Result<()> {
        self.conn.execute("DELETE FROM collections WHERE id = ?1", [id])?;
        Ok(())
    }

    pub fn set_collection(&mut self, ids: &[i64], collection_id: Option<i64>) -> Result<()> {
        let tx = self.conn.transaction()?;
        for id in ids {
            tx.execute("UPDATE items SET collection_id = ?1 WHERE id = ?2", params![collection_id, id])?;
        }
        tx.commit()?;
        Ok(())
    }

    fn delete_where(&self, condition: &str, args: &[Value]) -> Result<usize> {
        let sql = format!("DELETE FROM items WHERE {condition} RETURNING hash, kind");
        let mut stmt = self.conn.prepare(&sql)?;
        let removed: Vec<(String, String)> = stmt
            .query_map(params_from_iter(args.iter()), |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (hash, kind) in &removed {
            if kind == "image" {
                let _ = fs::remove_file(self.image_path(hash));
                let _ = fs::remove_file(self.thumb_path(hash));
            }
        }
        Ok(removed.len())
    }

    pub fn delete(&self, ids: &[i64]) -> Result<usize> {
        let mut n = 0;
        for id in ids {
            n += self.delete_where("id = ?", &[(*id).into()])?;
        }
        Ok(n)
    }

    /// Erases history. With `keep_protected`, pinned and collected entries stay.
    pub fn clear(&self, keep_protected: bool) -> Result<usize> {
        let cond = if keep_protected { "pinned = 0 AND collection_id IS NULL" } else { "1" };
        let n = self.delete_where(cond, &[])?;
        // Rewrite the files so deleted content does not linger on disk.
        self.conn.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(n)
    }

    /// Applies age and count limits. Pinned and collected entries are exempt.
    pub fn apply_retention(&self, s: &Settings) -> Result<usize> {
        const FREE: &str = "pinned = 0 AND collection_id IS NULL";
        let mut n = 0;
        if s.max_age_days > 0 {
            let cutoff = now_ms() - i64::from(s.max_age_days) * 86_400_000;
            n += self.delete_where(&format!("{FREE} AND last_copied_at < ?"), &[cutoff.into()])?;
        }
        if s.max_items > 0 {
            n += self.delete_where(
                &format!("id IN (SELECT id FROM items WHERE {FREE} ORDER BY last_copied_at DESC LIMIT -1 OFFSET ?)"),
                &[i64::from(s.max_items).into()],
            )?;
        }
        Ok(n)
    }

    /// Removes blob and thumbnail files that no row refers to.
    pub fn cleanup_orphans(&self) -> Result<usize> {
        let mut stmt = self.conn.prepare("SELECT hash || '.png' FROM items WHERE kind = 'image'")?;
        let live: HashSet<String> = stmt.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let mut removed = 0;
        for dir in ["blobs/images", "thumbnails"] {
            for entry in fs::read_dir(self.root.join(dir))? {
                let entry = entry?;
                if !live.contains(entry.file_name().to_string_lossy().as_ref()) && fs::remove_file(entry.path()).is_ok() {
                    removed += 1;
                }
            }
        }
        Ok(removed)
    }

    pub fn count(&self) -> Result<i64> {
        Ok(self.conn.query_row("SELECT COUNT(*) FROM items", [], |r| r.get(0))?)
    }

    pub fn settings(&self) -> Result<Settings> {
        let json: Option<String> = self
            .conn
            .query_row("SELECT value FROM settings WHERE key = 'app'", [], |r| r.get(0))
            .optional()?;
        Ok(json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }

    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        let json = serde_json::to_string(s).map_err(|e| Error::Invalid(e.to_string()))?;
        self.conn.execute(
            "INSERT INTO settings (key, value) VALUES ('app', ?1) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            [json],
        )?;
        Ok(())
    }
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
