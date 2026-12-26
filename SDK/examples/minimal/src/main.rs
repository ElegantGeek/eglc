//! EGLC 最小宿主：打开日志流、写一条记录、导出 JSONL。

use eglc::{Config, Core, Query};

fn main() -> std::io::Result<()> {
    let core = Core::open(Config {
        dir: "logs".into(),
        app_id: "my_app".into(),
        ..Config::default()
    })?;

    core.info(
        "app",
        "cold start",
        &format!(r#"{{"version":"{}"}}"#, env!("CARGO_PKG_VERSION")),
    )?;
    core.flush()?;

    let out = core.dir().join("export.jsonl");
    let count = core.export(&Query::default(), &out)?;
    println!("{count} records -> {}", out.display());
    Ok(())
}
