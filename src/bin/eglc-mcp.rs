//! `eglc-mcp`: MCP stdio server over an EGLC log directory.
//!
//! This binary is read-only. It points at the directory a host app writes and
//! lets an MCP client (Claude, Cursor, VS Code, ...) read the newest records.
//! `token` prints a one-line token; `connect` prints ready client artifacts.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
eglc-mcp - MCP stdio server for an EGLC log directory

USAGE:
    eglc-mcp --dir <log-dir>
    eglc-mcp --token <token>
    eglc-mcp token --dir <log-dir>
    eglc-mcp connect --dir <log-dir> [--client all|token|claude|cursor|vscode|json]

OPTIONS:
    --dir <path>     Host app's EGLC directory. Defaults to $EGLC_LOG_DIR.
    --token <value>  Token from `eglc-mcp token`; carries the log directory.
    --client <name>  connect output: all (default), token, claude, cursor, vscode, json.
    --version        Print the version.
    -h, --help       Print this help.

Token:
    A token is `eglc1_` plus base64url of {\"dir\":\"...\"}. It carries the log
    directory only: no device channel, no forwarding.
";

#[derive(PartialEq)]
enum Mode {
    Serve,
    Connect,
    Token,
}

fn main() -> ExitCode {
    let mut dir = std::env::var("EGLC_LOG_DIR").ok();
    let mut token: Option<String> = None;
    let mut client = "all".to_string();
    let mut mode = Mode::Serve;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "connect" => mode = Mode::Connect,
            "token" => mode = Mode::Token,
            "--dir" => match args.next() {
                Some(value) => dir = Some(value),
                None => return usage("--dir needs a value"),
            },
            "--token" => match args.next() {
                Some(value) => token = Some(value),
                None => return usage("--token needs a value"),
            },
            "--client" => match args.next() {
                Some(value) => client = value,
                None => return usage("--client needs a value"),
            },
            "--version" => {
                println!("eglc-mcp {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--help" | "-h" => {
                print!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            other => return usage(&format!("unknown argument: {other}")),
        }
    }

    let dir = match (dir, token) {
        (Some(dir), None) => dir,
        (None, Some(token)) => match eglc::mcp::parse_token(&token) {
            Some(dir) => dir.display().to_string(),
            None => return usage("token is not a valid eglc1_ token"),
        },
        (Some(_), Some(_)) => return usage("use either --dir or --token, not both"),
        (None, None) => return usage("--dir is required"),
    };

    match mode {
        Mode::Token => {
            println!("{}", eglc::mcp::token(Path::new(&dir)));
            ExitCode::SUCCESS
        }
        Mode::Connect => print_connect(&dir, &client),
        Mode::Serve => match eglc::mcp::serve_stdio(eglc::mcp::Options::new(dir)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("eglc-mcp: {error}");
                ExitCode::FAILURE
            }
        },
    }
}

fn print_connect(dir: &str, client: &str) -> ExitCode {
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("eglc-mcp"));
    let links = eglc::mcp::connect(&exe, Path::new(dir));
    let text = match client {
        "all" => links.render(),
        "json" => format!("{}\n", links.json),
        "token" => format!("{}\n", links.token),
        "claude" => format!("{}\n", links.claude),
        "cursor" => format!("{}\n", links.cursor),
        "vscode" => format!("{}\n", links.vscode),
        other => return usage(&format!("unknown client: {other}")),
    };
    print!("{text}");
    ExitCode::SUCCESS
}

fn usage(message: &str) -> ExitCode {
    eprintln!("eglc-mcp: {message}\n\n{USAGE}");
    ExitCode::from(2)
}
