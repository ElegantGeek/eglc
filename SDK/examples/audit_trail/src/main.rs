//! EGLC SDK 全流程示例：异步写入、会话、成对操作、隐私白名单、诊断错误、
//! 游标分页、导出、support bundle、统计与清理。

use eglc::{Config, Core, FsyncPolicy, Kind, Level, Order, Phase, Query};
use std::io;

fn main() -> io::Result<()> {
    let dir = std::env::temp_dir().join(format!("eglc-audit-trail-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);

    let core = Core::open(Config {
        dir: dir.clone(),
        app_id: "AuditDemo".into(),
        app_version: env!("CARGO_PKG_VERSION").into(),
        process_tag: "main".into(),
        max_file_bytes: 64 * 1024,
        max_files: 4,
        max_total_bytes: 4 * 1024 * 1024,
        fsync: FsyncPolicy::Batched,
        min_diag_level: Level::Debug,
        queue_capacity: 256,
        ..Config::default()
    })?;
    core.install_panic_hook();

    core.event("app.start", Phase::Start, "cold start", r#"{"cold":true}"#)?;

    let session = core.start_session("import");
    let session_id = session.id().to_string();
    core.event(
        "import.start",
        Phase::Start,
        "importing contacts",
        r#"{"source":"vcard"}"#,
    )?;

    let op = core.begin("import.parse", r#"{"count":42}"#);
    std::thread::sleep(std::time::Duration::from_millis(2));
    op.finish_with("parsed", r#"{"count":42}"#);

    let op = core.begin("import.commit", "{}");
    op.fail("disk full");

    // 只把白名单里的 key 写进日志；token 等字段被丢弃。
    let safe = eglc::filter_fields(
        r#"{"token":"secret","count":42,"path":"/x"}"#,
        &["count", "path"],
    );
    core.event("import.done", Phase::End, "done", &safe)?;

    // 错误只记稳定分类（permission_denied），不复制可能含敏感信息的错误消息。
    let err = io::Error::new(
        io::ErrorKind::PermissionDenied,
        "open /home/user/secret.conf failed",
    );
    core.diag_error(Level::Error, "storage", "write failed", &err)?;
    core.diag(Level::Debug, "import", "cache hit", r#"{"items":3}"#)?;
    session.finish()?;
    core.flush()?;

    let health = core.health();
    println!(
        "health: queued={} dropped={} failed={} last={}",
        health.queued, health.dropped, health.failed_writes, health.last_failure
    );

    // 游标分页：newest first，每页 3 条。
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
            println!(
                "  {} {:<6} {:<14} {}",
                r.kind.as_str(),
                r.level.as_str(),
                r.action,
                r.message
            );
        }
        if !page.has_more {
            break;
        }
        cursor = page.next_cursor;
    }
    println!("records via paging: {total}");

    let errs = core.query(&Query {
        kind: Some(Kind::Diag),
        min_level: Some(Level::Error),
        ..Query::default()
    })?;
    println!(
        "error diagnostics: {} (first action: {})",
        errs.items.len(),
        errs.items.first().map(|r| r.action.as_str()).unwrap_or("-")
    );

    let (path, count) = core.export_default(&Query::default(), "AuditDemo")?;
    println!("exported {count} records -> {}", path.display());

    let bundle = core.export_bundle(
        &Query {
            session: Some(session_id),
            ..Query::default()
        },
        &dir.join("support"),
        "AuditDemo",
    )?;
    println!(
        "support bundle: {} records -> {} (logs.jsonl / environment.txt / scope.txt)",
        bundle.records,
        bundle.dir.display()
    );

    let stats = core.stats()?;
    println!(
        "stats: records={} segments={} bytes={}",
        stats.records, stats.segments, stats.bytes
    );

    let preview = core.query(&Query {
        limit: 2,
        ..Query::default()
    })?;
    println!("jsonl preview:\n{}", preview.to_jsonl().trim_end());

    core.clear(0)?;
    println!("after clear: records={}", core.stats()?.records);
    let _ = std::fs::remove_dir_all(&dir);
    Ok(())
}
