//! Stage 11: catalog search <=50ms evidence, categories, favorites/recent.

use sanforge_core::mapdata::Catalog;
use sanforge_core::{Command, CommandBus, Ir, Transaction};
use std::time::Instant;

#[test]
fn catalog_search_is_under_50ms() {
    let cat = Catalog::open().expect("catalog opens");
    // Warm up the SQLite page cache and prepared statements.
    for q in ["tree", "wall", "infernus", "درخت", "دیوار"] {
        let hits = cat.search(q, "all", 24).unwrap();
        assert!(!hits.is_empty(), "query {q} should have hits");
    }
    let queries = [
        "tree",
        "wall",
        "house",
        "light",
        "fence",
        "rock",
        "infernus",
        "taxi",
        "police",
        "درخت",
        "دیوار",
        "ماشین",
    ];
    let mut total_us = 0u128;
    let mut max_us = 0u128;
    let mut samples = 0u128;
    for _ in 0..10 {
        for q in queries {
            let t = Instant::now();
            let hits = cat.search(q, "all", 24).unwrap();
            let us = t.elapsed().as_micros();
            total_us += us;
            max_us = max_us.max(us);
            samples += 1;
            assert!(!hits.is_empty(), "query {q} should have hits");
        }
    }
    let avg_ms = total_us as f64 / samples as f64 / 1000.0;
    let max_ms = max_us as f64 / 1000.0;
    println!(
        "catalog search: {} queries, avg {:.2} ms, max {:.2} ms (budget 50 ms)",
        samples, avg_ms, max_ms
    );
    assert!(avg_ms <= 50.0, "average search {avg_ms} ms > 50 ms budget");
    assert!(max_ms <= 200.0, "max search {max_ms} ms suspiciously slow");
}

#[test]
fn catalog_categories_have_counts_and_previews() {
    let cat = Catalog::open().unwrap();
    let raw = cat.categories_json().unwrap();
    let value: serde_json::Value = serde_json::from_str(&raw).unwrap();
    let arr = value.as_array().unwrap();
    assert!(arr.len() >= 5);
    let trees = arr
        .iter()
        .find(|c| c["id"] == "objects.trees")
        .expect("tree category present");
    assert!(trees["count"].as_i64().unwrap() > 0);
    assert!(!trees["preview"].as_array().unwrap().is_empty());
    assert!(arr.iter().any(|c| c["kind"] == "vehicle"));
    for c in arr {
        assert!(c["label_fa"].as_str().unwrap().len() > 1);
        assert!(c["count"].as_i64().unwrap() > 0);
    }
}

#[test]
fn favorites_and_recent_are_commands_with_undo() {
    let mut bus = CommandBus::new(Ir::new("کاتالوگ"));
    bus.execute(Transaction::human(
        "علاقه‌مندی",
        vec![Command::CatalogToggleFavorite {
            key: "object:615".into(),
        }],
    ))
    .unwrap();
    assert_eq!(bus.ir().systems.catalog_favorites, vec!["object:615"]);
    bus.execute(Transaction::human(
        "اخیر ۱",
        vec![Command::CatalogAddRecent {
            key: "object:615".into(),
        }],
    ))
    .unwrap();
    bus.execute(Transaction::human(
        "اخیر ۲",
        vec![Command::CatalogAddRecent {
            key: "vehicle:411".into(),
        }],
    ))
    .unwrap();
    assert_eq!(
        bus.ir().systems.catalog_recent,
        vec!["vehicle:411", "object:615"]
    );
    bus.undo().unwrap();
    assert_eq!(bus.ir().systems.catalog_recent, vec!["object:615"]);
    bus.execute(Transaction::human(
        "حذف علاقه‌مندی",
        vec![Command::CatalogToggleFavorite {
            key: "object:615".into(),
        }],
    ))
    .unwrap();
    assert!(bus.ir().systems.catalog_favorites.is_empty());
}
