//! EGLC 全流程示例：异步写入、级别筛选、游标分页、JSONL 导出、统计与清理。

use eglc::{Config, Core, FsyncPolicy, Level, Order, Query};
use std::io;

fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("eglc-full-flow-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let core = Core::open(Config {
        dir: dir.clone(),
        app_id: "FlowDemo".into(),
        process_tag: "main".into(),
        max_file_bytes: 64 * 1024,
        max_files: 4,
        max_total_bytes: 4 * 1024 * 1024,
        fsync: FsyncPolicy::Batched,
        min_level: Level::Debug,
        queue_capacity: 256,
        ..Config::default()
    })?;
    core.install_panic_hook();

    core.info("app", "cold start", r#"{"cold":true}"#)?;
    core.debug("import", "cache hit", r#"{"items":3}"#)?;
    core.info("import", "importing contacts", r#"{"source":"vcard"}"#)?;
    core.warn("import", "duplicate skipped", r#"{"count":2}"#)?;
    core.error(
        "storage",
        "write failed",
        r#"{"reason":"permission_denied"}"#,
    )?;
    core.info("app", "ready", r#"{"ok":true}"#)?;
    core.flush()?;

    let health = core.health();
    println!(
        "health: queued={} dropped={} failed={} last={}",
        health.queued, health.dropped, health.failed_writes, health.last_failure
    );

    // 最新优先的游标分页，每页 3 条。
    let mut cursor = None;
    let mut total = 0;
    loop {
        let page = core.query(&Query {
            order: Order::NewestFirst,
            limit: 3,
            cursor,
            ..Query::default()
        })?;
        total += page.items.len();
        for r in &page.items {
            println!("  {:<5} {:<14} {}", r.level.as_str(), r.target, r.message);
        }
        if !page.has_more {
            break;
        }
        cursor = page.next_cursor;
    }
    println!("records via paging: {total}");

    let errors = core.query(&Query {
        min_level: Some(Level::Error),
        ..Query::default()
    })?;
    println!(
        "error records: {} (first target: {})",
        errors.items.len(),
        errors
            .items
            .first()
            .map(|r| r.target.as_str())
            .unwrap_or("-")
    );

    let out = dir.join("flow.jsonl");
    let count = core.export(&Query::default(), &out)?;
    println!("exported {count} records -> {}", out.display());

    let stats = core.stats()?;
    println!(
        "stats: records={} segments={} bytes={}",
        stats.records, stats.segments, stats.bytes
    );

    core.clear(0)?;
    println!("after clear: records={}", core.stats()?.records);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
