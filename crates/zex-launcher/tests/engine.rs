use tempfile::TempDir;
use zex_launcher::engine::{Matcher, best_match, rank};
use zex_launcher::load_apps;
use zex_launcher::testkit::fake_item_app;

#[test]
fn empty_query_returns_everything() {
    let matcher = Matcher::new();
    let items = vec![
        fake_item_app("firefox", "Firefox"),
        fake_item_app("mako", "mako"),
    ];
    let scored = rank(items.iter(), "", &matcher);
    assert_eq!(scored.len(), 2);
}

#[test]
fn non_matching_query_returns_nothing() {
    let matcher = Matcher::new();
    let items = vec![fake_item_app("firefox", "Firefox")];
    let scored = rank(items.iter(), "zzzzz", &matcher);
    assert!(scored.is_empty());
}

#[test]
fn exact_match_ranks_first() {
    let matcher = Matcher::new();
    let items = vec![
        fake_item_app("ghostty", "Ghostty"),
        fake_item_app("gimp", "GIMP Image Editor"),
    ];
    let scored = rank(items.iter(), "gimp", &matcher);
    assert_eq!(scored.len(), 1);
    assert!(scored[0].score > 0);
    assert_eq!(scored[0].item.title(), "GIMP Image Editor");
}

#[test]
fn best_match_is_case_insensitive() {
    let items = vec![fake_item_app("firefox", "Firefox")];
    assert!(best_match(&items, "firefox").is_some());
    assert!(best_match(&items, "FIREFOX").is_some());
    assert!(best_match(&items, "fire").is_none());
}

#[test]
fn index_is_reused_across_loads() {
    let tmp = TempDir::new().unwrap();
    let path = tmp.path().join("index.db");
    let first = load_apps(Some(&path)).unwrap();
    assert!(path.exists(), "index file was written");
    let second = load_apps(Some(&path)).unwrap();
    assert_eq!(first, second);
}
