use sanforge_core::{canonical_pretty, CommandBus, Ir, Transaction};
fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "crates/core/tests/fixtures/full_rp.json".into());
    let mut bus = CommandBus::new(Ir::new("Golden RP"));
    let cmds = sanforge_core::templates::apply_template(bus.ir(), "full_rp").expect("template");
    bus.execute(Transaction::human("قالب کامل RP", cmds))
        .expect("apply template");
    let issues = bus.ir().validate();
    if !issues.is_empty() {
        for i in &issues {
            eprintln!("{}: {}", i.code, i.message_fa);
        }
        std::process::exit(1);
    }
    let json = canonical_pretty(bus.ir()).unwrap();
    std::fs::write(&path, json).unwrap();
    println!("wrote {path} nodes={} systems ok", bus.ir().nodes.len());
}
