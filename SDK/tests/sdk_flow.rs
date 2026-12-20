//! Public-API integration tests: exercise the SDK the way a host would, using
//! only symbols exported by the crate.

use eglc::{
    collect_stats, error_reason, export, export_file_name, filter_fields, query, sanitize_project,
    Config, Core, FsyncPolicy, Kind, Level, Order, Phase, Query, Record,
};
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn tmp(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("eglc-sdk-{name}-{}-{nanos}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn sdk_end_to_end_flow() {
    let dir = tmp("flow");
    let core = Core::open(Config {
        dir: dir.clone(),
        app_id: "SdkApp".into(),
        app_version: "1.2.3".into(),
        max_file_bytes: 32 * 1024,
        max_files: 8,
        fsync: FsyncPolicy::Never,
        min_diag_level: Level::Trace,
        queue_capacity: 128,
        ..Config::default()
    })
    .unwrap();

    core.event("app.start", Phase::Start, "boot", r#"{"cold":true}"#)
        .unwrap();
    let session = core.start_session("checkout");
    let sid = session.id().to_string();
    assert_eq!(core.current_session().as_deref(), Some(sid.as_str()));
    let op = core.begin("checkout.pay", r#"{"amount":12}"#);
    op.finish_with("paid", r#"{"ok":true}"#);
    core.diag(Level::Info, "pay", "charging", r#"{"ms":120}"#)
        .unwrap();
    let err = io::Error::new(io::ErrorKind::TimedOut, "secret host=example.com");
    core.diag_error(Level::Error, "pay", "request failed", &err)
        .unwrap();
    core.event("checkout.done", Phase::End, "ok", r#"{"items":2}"#)
        .unwrap();
    session.finish().unwrap();
    core.flush().unwrap();

    let health = core.health();
    assert_eq!(health.dropped, 0);
    assert_eq!(health.failed_writes, 0);
    assert_eq!(health.last_failure, "none");

    // Session filter: every record of the checkout lands under the same id.
    let session_page = core
        .query(&Query {
            session: Some(sid.clone()),
            order: Order::OldestFirst,
            limit: 100,
            ..Query::default()
        })
        .unwrap();
    assert!(
        session_page.items.len() >= 4,
        "{:?}",
        session_page.items.len()
    );
    assert!(session_page.items.iter().all(|r| r.session == sid));

    // Newest-first cursor paging returns every record exactly once.
    let mut paged = 0usize;
    let mut cursor = None;
    loop {
        let p = core
            .query(&Query {
                order: Order::NewestFirst,
                limit: 2,
                cursor,
                ..Query::default()
            })
            .unwrap();
        paged += p.items.len();
        if !p.has_more {
            break;
        }
        cursor = p.next_cursor;
    }
    let stats = core.stats().unwrap();
    assert_eq!(paged as u64, stats.records);
    assert_eq!(stats.segments, 1);
    assert!(stats.oldest_ns > 0 && stats.newest_ns >= stats.oldest_ns);

    // Page JSONL equals the exported file byte for byte.
    let page = core.query(&Query::default()).unwrap();
    let jsonl = page.to_jsonl();
    assert_eq!(jsonl.lines().count(), page.items.len());
    assert_eq!(jsonl.lines().next().unwrap(), page.items[0].to_json_line());
    assert!(page.to_json().contains("\"next_cursor\":"));

    let (path, count) = core.export_default(&Query::default(), "SdkApp").unwrap();
    assert_eq!(count as usize, page.items.len());
    assert_eq!(fs::read_to_string(&path).unwrap(), jsonl);
    assert!(path
        .file_name()
        .unwrap()
        .to_string_lossy()
        .starts_with("SdkApp-"));
    assert_eq!(path.extension().unwrap(), "jsonl");

    // Two quick exports into the same directory never share a path.
    let export_dir = dir.join("exports2");
    let (p1, _) = core
        .export_named(&Query::default(), &export_dir, "SdkApp")
        .unwrap();
    let (p2, _) = core
        .export_named(&Query::default(), &export_dir, "SdkApp")
        .unwrap();
    assert_ne!(p1, p2);
    assert!(p1.exists() && p2.exists());

    // Support bundle: logs + environment + privacy-safe scope.
    let bundle = core
        .export_bundle(&Query::default(), &dir.join("support"), "SdkApp")
        .unwrap();
    assert!(bundle.log_path.exists());
    assert_eq!(bundle.records, page.items.len() as u64);
    let environment = fs::read_to_string(&bundle.environment_path).unwrap();
    assert!(environment.contains("app: SdkApp 1.2.3"));
    let scope = fs::read_to_string(&bundle.scope_path).unwrap();
    assert!(scope.contains("keyword_filter: false"));
    assert!(!scope.contains("items"));

    drop(core);

    // Read-only entry points: external processes read without a Writer.
    let ro = query(&dir, &Query::default()).unwrap();
    assert_eq!(ro.items.len(), page.items.len());
    let ro_stats = collect_stats(&dir, 0).unwrap();
    assert_eq!(ro_stats.records, stats.records);
    let out = dir.join("readonly.jsonl");
    let n = export(&dir, &Query::default(), &out).unwrap();
    assert_eq!(n, stats.records);
    assert_eq!(fs::read_to_string(&out).unwrap(), ro.to_jsonl());

    // Clear removes every segment, including the active one.
    let core2 = Core::open(Config {
        dir: dir.clone(),
        app_id: "SdkApp".into(),
        ..Config::default()
    })
    .unwrap();
    let removed = core2.clear(0).unwrap();
    assert!(removed >= 1);
    assert_eq!(core2.stats().unwrap().records, 0);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn sdk_helpers_are_stable() {
    assert_eq!(
        filter_fields(r#"{"token":"abc","count":3}"#, &["count"]),
        r#"{"count":3}"#
    );
    assert_eq!(sanitize_project("My App/v2"), "My-App-v2");
    assert_eq!(sanitize_project("***"), "app");
    let name = export_file_name("MyApp", 1_700_000_000_123_000_000, 0);
    assert_eq!(name, "MyApp-20231114-221320.jsonl");
    assert_eq!(
        error_reason(&io::Error::new(io::ErrorKind::TimedOut, "secret")),
        "timed_out"
    );
    let rec = Record::new_event("x.y", Phase::Start, "m", "{}");
    assert_eq!(rec.kind, Kind::Event);
    assert!(rec.to_json_line().starts_with(r#"{"seq":0"#));
}
