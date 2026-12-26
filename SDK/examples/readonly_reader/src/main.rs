//! 只读读取示例：外部进程不调用 `Core::open`（不会创建 Writer、不触发 retention），
//! 直接用 `eglc::query` / `eglc::export` / `eglc::collect_stats` 读取宿主日志目录。

use eglc::{Config, Core, Level, Order, Query};
use std::io;

fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("eglc-readonly-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    // 宿主进程写入日志，然后关闭。
    {
        let core = Core::open(Config {
            dir: dir.clone(),
            app_id: "HostApp".into(),
            ..Config::default()
        })?;
        core.info("app", "boot", "{}")?;
        core.log(Level::Warn, "net", "slow request", r#"{"ms":1200}"#)?;
        core.flush()?;
    }

    // 只读进程：只读文件，不写日志。
    let page = eglc::query(
        &dir,
        &Query {
            order: Order::OldestFirst,
            limit: 10,
            ..Query::default()
        },
    )?;
    for r in &page.items {
        println!("{} {} {}", r.level.as_str(), r.target, r.message);
    }

    let stats = eglc::collect_stats(&dir, 0)?;
    println!(
        "stats: records={} segments={} bytes={}",
        stats.records, stats.segments, stats.bytes
    );

    let out = dir.join("export.jsonl");
    let n = eglc::export(&dir, &Query::default(), &out)?;
    println!("exported {n} records -> {}", out.display());
    println!("{}", page.to_jsonl().trim_end());

    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
