#![cfg(feature = "log-bridge")]
//! `log` facade bridge: third-party `log::*` macros land in the diag stream.

use eglc::{Config, Core, Kind, Level, Query};
use std::fs;

#[test]
fn log_macros_flow_into_diag_stream() {
    let dir = std::env::temp_dir().join(format!("eglc-log-bridge-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let core = Core::open(Config {
        dir: dir.clone(),
        app_id: "BridgeApp".into(),
        min_diag_level: Level::Trace,
        ..Config::default()
    })
    .unwrap();
    core.install_log_bridge().unwrap();
    log::info!("bridge ready {}", 1);
    log::warn!(target: "net", "retry scheduled");

    let page = core
        .query(&Query {
            kind: Some(Kind::Diag),
            ..Query::default()
        })
        .unwrap();
    assert!(
        page.items.iter().any(|r| r.message == "bridge ready 1"),
        "{:?}",
        page.items.len()
    );
    assert!(page
        .items
        .iter()
        .any(|r| r.action == "net" && r.level == Level::Warn));
    let _ = fs::remove_dir_all(&dir);
}
