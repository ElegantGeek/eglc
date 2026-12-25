#![forbid(unsafe_code)]
//! # eglc
//!
//! EGLC: an embeddable Rust log core for host projects.
//! It owns three things that are painful to redo per platform:
//!
//! 1. **Two streams, one file format.** Business/audit events (`screen.open`,
//!    `file.save`) and diagnostic lines (`level/target/message`) are stored in the
//!    same append-only segment, distinguished by a `kind` byte.
//! 2. **A read side.** Query with a stable cursor, count, stats and export to
//!    JSONL. UI layers never parse the binary format themselves.
//! 3. **Crash tolerance.** Every frame carries a CRC32; a reader stops at the first
//!    damaged frame, so a killed process loses only the tail it was writing.
//!
//! The component is dependency-free by default (the optional `log-bridge` feature adds
//! the `log` facade so third-party Rust libraries can flow into the same pipeline).
//!
//! AI agents integrating this component should read `meta/AGENTS.md` and
//! `docs/ADOPT.md` before writing host-project code.
//!
//! ```no_run
//! use eglc::{Config, Core, Phase, Query};
//!
//! let core = Core::open(Config { dir: "/tmp/app-logs".into(), app_id: "demo".into(), ..Config::default() })?;
//! core.event("app.start", Phase::Start, "cold start", r#"{"version":"1.0"}"#)?;
//! let op = core.begin("screen.open", r#"{"screen":"Main"}"#);
//! op.finish();
//! let page = core.query(&Query { action_prefix: "screen.".into(), ..Query::default() })?;
//! println!("{}", page.to_json());
//! # Ok::<(), std::io::Error>(())
//! ```

pub mod privacy {
    pub use eglc_privacy::*;
}

pub use eglc_core::{error_reason, Config, Core, Health, Op, Session, SupportBundle};
pub use eglc_export::{export, export_file_name, sanitize_project};
pub use eglc_model::{Kind, Level, Phase, Record};
pub use eglc_privacy::filter_fields;
pub use eglc_query::{query, Order, Page, Query};
pub use eglc_reader::{collect_stats, Stats};
pub use eglc_time::now_ns;
pub use eglc_writer::FsyncPolicy;
