#![forbid(unsafe_code)]
//! Record model shared by EGLC writers, readers, queries and exports.

//! Record model: two streams (audit events + diagnostics) share one frame format.

use std::fmt;

use eglc_time::format_iso;

/// Severity. Numeric order matters: filters use `>=`.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Level {
    Trace = 0,
    #[default]
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
    Fatal = 5,
}

impl Level {
    pub fn from_u8(v: u8) -> Level {
        match v {
            0 => Level::Trace,
            1 => Level::Debug,
            2 => Level::Info,
            3 => Level::Warn,
            4 => Level::Error,
            _ => Level::Fatal,
        }
    }

    pub fn parse(s: &str) -> Option<Level> {
        match s.to_ascii_lowercase().as_str() {
            "trace" | "t" => Some(Level::Trace),
            "debug" | "d" => Some(Level::Debug),
            "info" | "i" => Some(Level::Info),
            "warn" | "warning" | "w" => Some(Level::Warn),
            "error" | "e" => Some(Level::Error),
            "fatal" | "f" => Some(Level::Fatal),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Level::Trace => "trace",
            Level::Debug => "debug",
            Level::Info => "info",
            Level::Warn => "warn",
            Level::Error => "error",
            Level::Fatal => "fatal",
        }
    }

    /// Four-char label used by the plain-text exporter.
    pub fn label(&self) -> &'static str {
        match self {
            Level::Trace => "TRACE",
            Level::Debug => "DEBUG",
            Level::Info => "INFO ",
            Level::Warn => "WARN ",
            Level::Error => "ERROR",
            Level::Fatal => "FATAL",
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Audit lifecycle phase. `Start`/`End` pairs are what make "opened X, closed Y"
/// reconstructable without the caller having to compute durations by hand.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Phase {
    Start = 0,
    End = 1,
    Fail = 2,
    #[default]
    Info = 3,
    /// Used by diagnostic records that have no lifecycle.
    None = 255,
}

impl Phase {
    pub fn parse(s: &str) -> Option<Phase> {
        match s.to_ascii_lowercase().as_str() {
            "start" | "begin" | "open" => Some(Phase::Start),
            "end" | "finish" | "close" => Some(Phase::End),
            "fail" | "error" => Some(Phase::Fail),
            "info" | "point" => Some(Phase::Info),
            "" | "none" => Some(Phase::None),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Phase::Start => "start",
            Phase::End => "end",
            Phase::Fail => "fail",
            Phase::Info => "info",
            Phase::None => "none",
        }
    }
}

impl fmt::Display for Phase {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Business / audit event: what the user or app did.
    Event = 0,
    /// Diagnostic log line: what the code was thinking.
    Diag = 1,
}

impl Kind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Kind::Event => "event",
            Kind::Diag => "diag",
        }
    }
}

/// One stored record. Field strings are owned because a record may outlive the
/// call that produced it (background flush, FFI page, export).
#[derive(Clone, Debug)]
pub struct Record {
    pub seq: u64,
    pub ts_ns: u64,
    pub kind: Kind,
    pub level: Level,
    pub phase: Phase,
    pub thread_id: u64,
    pub line: u32,
    pub duration_ns: u64,
    /// Event: action name such as `screen.open`. Diag: target/module.
    pub action: String,
    pub message: String,
    /// Raw JSON object supplied by the caller. Stored verbatim; never parsed by the core.
    pub fields: String,
    pub file: String,
    /// Optional correlation id. The core fills this from the thread-local
    /// session guard when the caller leaves it empty.
    pub session: String,
}

impl Record {
    pub fn new_event(action: &str, phase: Phase, message: &str, fields: &str) -> Record {
        Record {
            seq: 0,
            ts_ns: 0,
            kind: Kind::Event,
            level: match phase {
                Phase::Fail => Level::Error,
                _ => Level::Info,
            },
            phase,
            thread_id: 0,
            line: 0,
            duration_ns: 0,
            action: action.to_string(),
            message: message.to_string(),
            fields: if fields.is_empty() {
                "{}".to_string()
            } else {
                fields.to_string()
            },
            file: String::new(),
            session: String::new(),
        }
    }

    /// The record as one JSON object (no trailing newline), byte-for-byte the
    /// same encoding JSONL export writes. Useful when a host renders records
    /// itself (log viewer, "copy logs" button, its own MCP tool).
    pub fn to_json_line(&self) -> String {
        let mut s = String::with_capacity(200);
        crate::record_json(&mut s, self);
        s
    }
}

pub fn record_json(s: &mut String, r: &Record) {
    s.push_str("{\"seq\":");
    s.push_str(&r.seq.to_string());
    s.push_str(",\"ts_ns\":");
    s.push_str(&r.ts_ns.to_string());
    s.push_str(",\"ts\":\"");
    s.push_str(&format_iso(r.ts_ns));
    s.push_str("\",\"kind\":\"");
    s.push_str(r.kind.as_str());
    s.push_str("\",\"level\":\"");
    s.push_str(r.level.as_str());
    s.push_str("\",\"phase\":\"");
    s.push_str(r.phase.as_str());
    s.push_str("\",\"action\":\"");
    eglc_json::escape_into(s, &r.action);
    s.push_str("\",\"message\":\"");
    eglc_json::escape_into(s, &r.message);
    s.push_str("\",\"fields\":");
    if eglc_json::looks_like_object(&r.fields) {
        eglc_json::push_object_single_line(s, &r.fields);
    } else {
        s.push_str("{\"_raw\":\"");
        eglc_json::escape_into(s, &r.fields);
        s.push_str("\"}");
    }
    s.push_str(",\"session\":\"");
    eglc_json::escape_into(s, &r.session);
    s.push_str("\",\"file\":\"");
    eglc_json::escape_into(s, &r.file);
    s.push_str("\",\"line\":");
    s.push_str(&r.line.to_string());
    s.push_str(",\"thread\":");
    s.push_str(&r.thread_id.to_string());
    s.push_str(",\"duration_ns\":");
    s.push_str(&r.duration_ns.to_string());
    s.push('}');
}
