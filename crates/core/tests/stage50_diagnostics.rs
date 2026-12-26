use sanforge_core::diagnostics::translate_log;

#[test]
fn translates_runtime19_crashdetect_and_ok_logs() {
    let runtime19 = "[12:00:01] Script[gamemodes/test.amx]: Run time error 19: \"File or function is not found\"\n";
    let d = translate_log(runtime19);
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].code, "runtime_error_19");
    assert!(d[0].title_fa.contains("Runtime Error 19"));
    assert!(d[0].explanation_fa.contains("پلاگین"));
    assert!(d[0].fixes_fa.len() >= 2);

    let crash = "[debug] #0 00001234 in public OnGameModeInit () from test.amx\n[debug] Backtrace (most recent call first):\n";
    let d2 = translate_log(crash);
    assert!(d2.iter().any(|x| x.code == "crashdetect"));

    let ok = "[Info] [SanForge] gamemode initialized\n";
    let d3 = translate_log(ok);
    assert_eq!(d3[0].code, "boot_ok");
    assert_eq!(d3[0].severity, "ok");
    assert!(translate_log("").is_empty());
    assert!(translate_log("random noise\n").is_empty());
}
