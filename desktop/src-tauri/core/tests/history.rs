use copier_core::history::prepare;
use copier_core::{Capture, Kind, Query, Settings, Store};
use std::path::PathBuf;
use std::time::Instant;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    (dir, store)
}

fn text(s: &Store, t: &str) -> i64 {
    s.capture(Capture::Text(t.into())).unwrap().unwrap()
}

fn image(s: &Store, shade: u8) -> i64 {
    let rgba = vec![shade; 640 * 480 * 4];
    s.capture(Capture::Image { width: 640, height: 480, rgba }).unwrap().unwrap()
}

fn search(s: &Store, q: &str) -> Vec<String> {
    s.list(&Query { text: q.into(), ..Default::default() }).unwrap().into_iter().map(|i| i.preview).collect()
}

fn files_in(s: &Store, dir: &str) -> usize {
    std::fs::read_dir(s.root().join(dir)).unwrap().count()
}

#[test]
fn stores_text_exactly_and_persists_across_restart() {
    let dir = tempfile::tempdir().unwrap();
    let original = "  line one\r\n\tline two — ünïcode 🎉  \n";
    let id = {
        let s = Store::open(dir.path()).unwrap();
        text(&s, original)
    };
    let s = Store::open(dir.path()).unwrap();
    assert_eq!(s.get(id).unwrap().text, original);
    assert_eq!(s.count().unwrap(), 1);
}

#[test]
fn repeated_copies_do_not_duplicate_and_move_to_top() {
    let (_d, s) = store();
    let a = text(&s, "alpha");
    text(&s, "beta");
    assert_eq!(text(&s, "alpha"), a);
    assert_eq!(s.count().unwrap(), 2);
    assert_eq!(search(&s, ""), ["alpha", "beta"]);
    assert_eq!(s.get(a).unwrap().item.copy_count, 2);
    assert!(s.capture(Capture::Text(" \n\t ".into())).unwrap().is_none());
}

#[test]
fn large_text_is_kept_whole_but_previewed_short() {
    let (_d, s) = store();
    let big = "word ".repeat(1_000_000);
    let id = text(&s, &big);
    assert_eq!(s.get(id).unwrap().text.len(), big.len());
    assert!(s.list(&Query::default()).unwrap()[0].preview.len() <= 300);
}

#[test]
fn search_substrings_short_terms_multiple_words_and_ranking() {
    let (_d, s) = store();
    text(&s, "invoice number 4471 for Acme");
    text(&s, "https://docs.rs/rusqlite/latest");
    text(&s, "acme");
    text(&s, "100% sure_thing \"quoted\"");
    assert_eq!(search(&s, "sqli"), ["https://docs.rs/rusqlite/latest"]);
    assert_eq!(search(&s, "ACME 4471").len(), 1);
    assert_eq!(search(&s, "acme")[0], "acme", "exact match outranks newer and longer");
    assert_eq!(search(&s, "rs").len(), 1);
    assert_eq!(search(&s, "%").len(), 1, "wildcards are literal");
    assert_eq!(search(&s, "\"quoted\"").len(), 1);
    assert!(search(&s, "' OR 1=1 --").is_empty());
    assert_eq!(search(&s, "link").len(), 1, "type name is searchable");
}

#[test]
fn images_are_lossless_with_thumbnails() {
    let (_d, s) = store();
    let id = image(&s, 200);
    assert_eq!(image(&s, 200), id);
    let full = image::load_from_memory(&s.image_bytes(id, false).unwrap()).unwrap().to_rgba8();
    assert_eq!((full.width(), full.height(), full.get_pixel(5, 5).0), (640, 480, [200; 4]));
    let thumb = image::load_from_memory(&s.image_bytes(id, true).unwrap()).unwrap();
    assert_eq!((thumb.width(), thumb.height()), (320, 240));
    s.delete(&[id]).unwrap();
    assert_eq!(files_in(&s, "blobs/images") + files_in(&s, "thumbnails"), 0);
}

#[test]
fn file_references() {
    let (_d, s) = store();
    s.capture(Capture::Files(vec![PathBuf::from("/music/song.mp3")])).unwrap();
    s.capture(Capture::Files(vec![PathBuf::from("/docs/report.pdf"), PathBuf::from("/docs/a.txt")])).unwrap();
    let items = s.list(&Query::default()).unwrap();
    assert_eq!(items[0].kind, Kind::FileReference);
    assert_eq!(items[1].kind, Kind::Audio);
    assert_eq!(items[0].preview, "report.pdf, a.txt");
    assert_eq!(search(&s, "report").len(), 1);
}

#[test]
fn retention_and_clear_respect_pins_and_collections() {
    let (_d, mut s) = store();
    let pinned = text(&s, "pinned");
    let kept = text(&s, "collected");
    s.set_pinned(pinned, true).unwrap();
    let c = s.create_collection("Work").unwrap();
    assert!(s.create_collection("work").is_err());
    s.set_collection(&[kept], Some(c)).unwrap();
    assert_eq!(search(&s, "work"), ["collected"]);
    image(&s, 1);
    for i in 0..10 {
        text(&s, &format!("item {i}"));
    }
    s.apply_retention(&Settings { max_items: 3, ..Default::default() }).unwrap();
    assert_eq!(s.count().unwrap(), 5);
    assert_eq!(files_in(&s, "blobs/images"), 0, "trimmed image files are removed");
    s.clear(true).unwrap();
    assert_eq!(s.count().unwrap(), 2);
    s.delete_collection(c).unwrap();
    assert_eq!(s.get(kept).unwrap().item.collection_id, None);
    s.clear(false).unwrap();
    assert_eq!(s.count().unwrap(), 0);
}

#[test]
fn age_retention() {
    let (dir, s) = store();
    let old = text(&s, "old");
    text(&s, "new");
    let raw = rusqlite::Connection::open(dir.path().join("copier.db")).unwrap();
    raw.execute("UPDATE items SET last_copied_at = 1000 WHERE id = ?1", [old]).unwrap();
    s.apply_retention(&Settings { max_age_days: 30, ..Default::default() }).unwrap();
    assert_eq!(search(&s, ""), ["new"]);
}

#[test]
fn clear_all_leaves_no_plaintext_on_disk() {
    let (dir, s) = store();
    text(&s, "hunter2-very-secret-value");
    s.clear(false).unwrap();
    for f in ["copier.db", "copier.db-wal"] {
        let bytes = std::fs::read(dir.path().join(f)).unwrap_or_default();
        assert!(!bytes.windows(12).any(|w| w == b"hunter2-very"), "{f} still holds the secret");
    }
}

#[test]
fn orphan_cleanup_and_corrupt_database_recovery() {
    let dir = tempfile::tempdir().unwrap();
    {
        let s = Store::open(dir.path()).unwrap();
        image(&s, 3);
        std::fs::write(s.root().join("thumbnails/stray.png"), b"x").unwrap();
        assert_eq!(s.cleanup_orphans().unwrap(), 1);
    }
    for f in ["copier.db-wal", "copier.db-shm"] {
        let _ = std::fs::remove_file(dir.path().join(f));
    }
    std::fs::write(dir.path().join("copier.db"), vec![0x5a; 8192]).unwrap();
    let s = Store::open(dir.path()).unwrap();
    assert_eq!(s.count().unwrap(), 0);
    let kept = std::fs::read_dir(dir.path())
        .unwrap()
        .filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().contains("corrupt"))
        .count();
    assert_eq!(kept, 1);
}

#[test]
fn settings_round_trip() {
    let (_d, s) = store();
    assert_eq!(s.settings().unwrap(), Settings::default());
    let changed = Settings { max_items: 7, capture_paused: true, ..Default::default() };
    s.save_settings(&changed).unwrap();
    assert_eq!(s.settings().unwrap(), changed);
}

#[test]
fn search_stays_fast_with_50k_items() {
    let (_d, s) = store();
    for i in 0..50_000 {
        let p = prepare(Capture::Text(format!("clipboard entry number {i} with some filler words"))).unwrap().unwrap();
        s.insert(p, None).unwrap();
    }
    for q in ["", "number 4999", "filler", "49999", "zzzzz", "49"] {
        let t = Instant::now();
        let n = search(&s, q).len();
        let ms = t.elapsed().as_millis();
        println!("query {q:?}: {n} results in {ms} ms");
        assert!(ms < 1000, "query {q:?} took {ms} ms");
    }
}
