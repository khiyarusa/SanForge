use sanforge_core::{canonical_json, Command, CommandBus, Ir, ProjectStore, Transaction, Vec3};
use uuid::Uuid;

#[test]
fn sqlite_save_load_and_autosave_recovery() {
    let dir = std::env::temp_dir().join(format!("sanforge-store-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("project.sqlite");

    let mut bus = CommandBus::new(Ir::new("پروژهٔ ذخیره"));
    let id = Uuid::new_v4();
    bus.execute(Transaction::human(
        "گذاشتن آبجکت",
        vec![Command::PlaceObject {
            id,
            name: "دیوار".into(),
            model: 19473,
            pos: Vec3::new(2485.0, -1666.0, 13.5),
            rot: Vec3::new(0.0, 0.0, 90.0),
        }],
    ))
    .unwrap();

    {
        let store = ProjectStore::open(&path).unwrap();
        store.save(bus.ir()).unwrap();
        let entry = bus.log().last().unwrap();
        let affected = serde_json::to_string(&entry.affected).unwrap();
        store
            .append_autosave(&entry.label_fa, "human", &affected, bus.ir())
            .unwrap();
        assert_eq!(store.autosave_count().unwrap(), 1);
    }

    let store = ProjectStore::open(&path).unwrap();
    let loaded = store.load().unwrap().unwrap();
    assert_eq!(
        canonical_json(&loaded).unwrap(),
        canonical_json(bus.ir()).unwrap()
    );
    let recovered = store.recover_latest().unwrap().unwrap();
    assert_eq!(
        canonical_json(&recovered).unwrap(),
        canonical_json(bus.ir()).unwrap()
    );

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn empty_store_loads_none() {
    let store = ProjectStore::open_in_memory().unwrap();
    assert!(store.load().unwrap().is_none());
    assert!(store.recover_latest().unwrap().is_none());
    assert_eq!(
        canonical_json(&Ir::new("خالی")).unwrap(),
        canonical_json(&Ir::new("خالی")).unwrap()
    );
}
