//! Deterministic randomized regression tests for storage, query and export.

use eglc::{Config, Core, Level, Order, Query};
use std::fs;

fn tmp(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "eglc-random-{}-{}-{}",
        name,
        std::process::id(),
        eglc::now_ns()
    ));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn collect_messages(core: &Core, mut q: Query, order: Order) -> Vec<String> {
    q.order = order;
    let mut out = Vec::new();
    let mut cursor = None;
    loop {
        q.cursor = cursor;
        let page = core.query(&q).unwrap();
        out.extend(page.items.iter().map(|r| r.message.clone()));
        if !page.has_more {
            assert!(
                page.next_cursor.is_none(),
                "last page must not carry a cursor"
            );
            break;
        }
        assert!(page.next_cursor.is_some(), "has_more=true needs a cursor");
        cursor = page.next_cursor;
    }
    out
}

#[test]
fn randomized_paging_filters_and_export_are_consistent() {
    for case in 0..6usize {
        let dir = tmp(&format!("case{case}"));
        let core = Core::open(Config {
            dir: dir.clone(),
            app_id: "random".into(),
            max_file_bytes: 8 * 1024,
            max_files: 16,
            max_total_bytes: 4 * 1024 * 1024,
            min_level: Level::Trace,
            ..Config::default()
        })
        .unwrap();

        let mut seed = 0x1234_5678u64 ^ (case as u64);
        let mut all = Vec::new();
        for i in 0..420usize {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let level = match (seed >> 32) % 6 {
                0 => Level::Trace,
                1 => Level::Debug,
                2 => Level::Info,
                3 => Level::Warn,
                4 => Level::Error,
                _ => Level::Fatal,
            };
            let target = match (seed >> 24) % 6 {
                0 => "app",
                1 => "net.retry",
                2 => "net.dns",
                3 => "storage",
                4 => "ui.render",
                _ => "worker",
            };
            let message = format!("msg-{case}-{i}-{level}");
            let fields = if i % 31 == 0 {
                // invalid fields should be wrapped at read/export time, not crash
                "{broken".to_string()
            } else {
                format!("{{\"i\":{i},\"case\":{case}}}")
            };
            core.log(level, target, &message, &fields).unwrap();
            all.push((level, target.to_string(), message));
        }
        core.flush().unwrap();

        // Oldest pages reconstruct the complete write order.
        let oldest = collect_messages(
            &core,
            Query {
                limit: 17,
                ..Query::default()
            },
            Order::OldestFirst,
        );
        assert_eq!(oldest, all.iter().map(|x| x.2.clone()).collect::<Vec<_>>());

        // Newest pages are the exact reverse, with no loss or duplicates.
        let newest = collect_messages(
            &core,
            Query {
                limit: 19,
                ..Query::default()
            },
            Order::NewestFirst,
        );
        let mut rev = oldest.clone();
        rev.reverse();
        assert_eq!(newest, rev);

        // Filters produce the same matching set in both directions.
        for (min_level, target_prefix, keyword) in [
            (Some(Level::Warn), String::new(), String::new()),
            (None, "net.".to_string(), String::new()),
            (Some(Level::Info), String::new(), format!("msg-{case}-2")),
        ] {
            let q = Query {
                min_level,
                target_prefix: target_prefix.clone(),
                keyword: keyword.clone(),
                ..Query::default()
            };
            let expected: Vec<String> = all
                .iter()
                .filter(|(l, t, m)| {
                    min_level.is_none_or(|min| *l >= min)
                        && (target_prefix.is_empty() || t.starts_with(&target_prefix))
                        && (keyword.is_empty() || m.contains(&keyword))
                })
                .map(|x| x.2.clone())
                .collect();
            let o = collect_messages(&core, q.clone(), Order::OldestFirst);
            let n = collect_messages(&core, q, Order::NewestFirst);
            let mut nr = n.clone();
            nr.reverse();
            assert_eq!(o, expected);
            assert_eq!(nr, expected);
        }

        let page = core
            .query(&Query {
                limit: 50,
                ..Query::default()
            })
            .unwrap();
        let jsonl = page.to_jsonl();
        assert_eq!(jsonl.lines().count(), page.items.len());

        let out_old = dir.join("old.jsonl");
        assert_eq!(
            core.export(&Query::default(), &out_old).unwrap(),
            all.len() as u64
        );
        let old_text = fs::read_to_string(&out_old).unwrap();
        assert_eq!(old_text.lines().count(), all.len());
        assert_eq!(
            old_text,
            core.query(&Query {
                limit: 10000,
                ..Query::default()
            })
            .unwrap()
            .to_jsonl()
        );

        let out_new = dir.join("new.jsonl");
        let q_new = Query {
            order: Order::NewestFirst,
            ..Query::default()
        };
        assert_eq!(core.export(&q_new, &out_new).unwrap(), all.len() as u64);
        let new_text = fs::read_to_string(&out_new).unwrap();
        let new_messages: Vec<&str> = new_text
            .lines()
            .map(|l| {
                l.split("\"message\":\"")
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap()
            })
            .collect();
        assert_eq!(new_messages, rev);

        let stats = core.stats().unwrap();
        assert_eq!(stats.records, all.len() as u64);
        assert!(stats.segments >= 1);

        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn write_after_clear_all_works_in_sync_and_async_modes() {
    for async_mode in [false, true] {
        let dir = tmp(&format!("clear-rewrite-{async_mode}"));
        let core = Core::open(Config {
            dir: dir.clone(),
            app_id: "rewrite".into(),
            queue_capacity: if async_mode { 64 } else { 0 },
            ..Config::default()
        })
        .unwrap();
        for i in 0..40 {
            core.info("before", &format!("old-{i}"), "{}").unwrap();
        }
        core.flush().unwrap();
        assert!(core.clear(0).unwrap() >= 1);
        assert_eq!(core.query(&Query::default()).unwrap().items.len(), 0);
        for i in 0..3 {
            core.info("after", &format!("new-{i}"), "{}").unwrap();
        }
        core.flush().unwrap();
        let page = core.query(&Query::default()).unwrap();
        assert_eq!(page.items.len(), 3);
        assert!(page.items.iter().all(|r| r.target == "after"));
        assert_eq!(core.stats().unwrap().records, 3);
        drop(core);
        let core = Core::open(Config {
            dir: dir.clone(),
            app_id: "rewrite".into(),
            ..Config::default()
        })
        .unwrap();
        assert_eq!(core.query(&Query::default()).unwrap().items.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }
}
