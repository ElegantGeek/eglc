//! 把第三方 crate 的 `log` 宏接入 EGLC 诊断流（feature `log-bridge`）。

use eglc::{Config, Core, Kind, Level, Query};
use log::{info, warn};
use std::io;

fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("eglc-log-bridge-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let core = Core::open(Config {
        dir,
        app_id: "BridgeDemo".into(),
        min_diag_level: Level::Trace,
        ..Config::default()
    })?;

    match core.install_log_bridge() {
        Ok(()) => {
            info!("bridge ready");
            warn!(target: "net", "retry scheduled");
        }
        Err(_) => println!("a logger is already installed; bridge skipped"),
    }

    let page = core.query(&Query {
        kind: Some(Kind::Diag),
        ..Query::default()
    })?;
    for r in &page.items {
        println!("{} {} {}", r.level.as_str(), r.action, r.message);
    }
    println!("diagnostics: {}", page.items.len());
    Ok(())
}
