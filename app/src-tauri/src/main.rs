//! ctxscrub desktop app — a thin, honest shell around the ctxscrub CLI.
//!
//! The GUI lets the user paste candidate context entries (JSONL, or
//! plain text lines) or drop/pick a candidates file / ledger file,
//! then runs the bundled `ctxscrub` CLI sidecar (`scan`, `verify`,
//! `demo`, `bench`) and shows exit code + structured JSON + raw
//! output. No checking logic is reimplemented here, nothing is
//! uploaded, and the user's files are never modified: pasted text is
//! written to a temp file for the CLI and deleted afterwards.

// Don't pop a console window next to the GUI on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::Serialize;
use tauri::{DragDropEvent, Emitter, WindowEvent};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize)]
struct RunResult {
    /// Display form of the command that was run.
    command: String,
    stdout: String,
    stderr: String,
    exit_code: Option<i32>,
    report: Option<serde_json::Value>,
    /// How pasted input was interpreted: "jsonl" | "plain" | "".
    input_mode: String,
}

fn sidecar_file_name() -> &'static str {
    if cfg!(windows) {
        "ctxscrub.exe"
    } else {
        "ctxscrub"
    }
}

/// Places the CLI binary might legitimately be, best first:
/// 1. `CTXSCRUB_BIN` env var (developer override).
/// 2. Next to this executable — where Tauri's `externalBin` sidecar
///    lands in every bundle format. The GUI binary is named
///    `ctxscrub-app` precisely so this file can keep the CLI's name.
/// 3. `binaries/` next to the executable (some dev layouts).
/// 4. Dev fallback: CLI built at the repository root.
fn sidecar_candidates() -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    if let Ok(p) = std::env::var("CTXSCRUB_BIN") {
        let p = p.trim();
        if !p.is_empty() {
            out.push(PathBuf::from(p));
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            out.push(dir.join(sidecar_file_name()));
            out.push(dir.join("binaries").join(sidecar_file_name()));
        }
        for ancestor in exe.ancestors() {
            out.push(
                ancestor
                    .join("target")
                    .join("release")
                    .join(sidecar_file_name()),
            );
            out.push(
                ancestor
                    .join("target")
                    .join("debug")
                    .join(sidecar_file_name()),
            );
        }
    }
    out.push(Path::new("../../target/release").join(sidecar_file_name()));
    out.push(Path::new("../target/release").join(sidecar_file_name()));
    out
}

fn resolve_sidecar() -> Result<PathBuf, String> {
    let me = std::env::current_exe().ok();
    for cand in sidecar_candidates() {
        if !cand.is_file() {
            continue;
        }
        if let (Some(me), Ok(canon)) = (&me, cand.canonicalize()) {
            if let Ok(me_canon) = me.canonicalize() {
                if canon == me_canon {
                    continue; // never "find" ourselves
                }
            }
        }
        return Ok(cand);
    }
    Err("找不到打包的 ctxscrub 检查程序（sidecar），没法扫描。\
         如果你是自己从源码构建的，先在仓库根目录 cargo build --release，\
         再按 app/README.md 把 CLI 复制成 src-tauri/binaries/ctxscrub-<target-triple>。"
        .to_string())
}

fn normalize_lang(lang: &str) -> &'static str {
    if lang == "en" {
        "en"
    } else {
        "zh"
    }
}

fn run_cli(args: &[String], input_mode: &str) -> Result<RunResult, String> {
    let bin = resolve_sidecar()?;
    // argv array, no shell: paths/text with spaces or $(...) stay data.
    let output = Command::new(&bin)
        .args(args)
        .output()
        .map_err(|e| format!("启动 ctxscrub 检查程序失败：{}（{e}）", bin.display()))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let report = serde_json::from_str::<serde_json::Value>(stdout.trim()).ok();
    Ok(RunResult {
        command: format!("ctxscrub {}", args.join(" ")),
        stdout,
        stderr,
        exit_code: output.status.code(),
        report,
        input_mode: input_mode.to_string(),
    })
}

fn base_args(lang: &str) -> Vec<String> {
    vec![
        "--json".into(),
        "--lang".into(),
        normalize_lang(lang).into(),
    ]
}

static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);

fn temp_file(contents: &str) -> Result<PathBuf, String> {
    let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("ctxscrub-app-{}-{seq}.jsonl", std::process::id()));
    std::fs::write(&path, contents).map_err(|e| format!("写临时文件失败：{e}"))?;
    Ok(path)
}

/// Scan pasted text. JSONL (first non-empty line starts with `{` or
/// the whole text is a JSON array) is passed through verbatim. Plain
/// text lines are wrapped honestly as low-trust `tooldata` from a
/// pasted source, so the injection rule can flag instruction-like
/// lines — the UI says this is what happened.
#[tauri::command]
async fn scan_text(text: String, scope: String, lang: String) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err("先粘贴要体检的上下文条目（JSONL 或纯文本，每行一条）。".to_string());
        }
        let first = trimmed.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
        let (contents, mode) = if first.trim_start().starts_with('{') || trimmed.starts_with('[') {
            (text.clone(), "jsonl")
        } else {
            let scope = if scope.trim().is_empty() {
                "default"
            } else {
                scope.trim()
            };
            let mut lines = Vec::new();
            for (i, line) in text.lines().enumerate() {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                lines.push(
                    serde_json::json!({
                        "id": format!("paste-{}", i + 1),
                        "kind": "tooldata",
                        "text": line,
                        "scope": scope,
                        "source": {"kind": "web", "ref": "pasted-in-app"},
                    })
                    .to_string(),
                );
            }
            (lines.join("\n"), "plain")
        };
        let tmp = temp_file(&contents)?;
        let mut args = base_args(&lang);
        args.push("scan".into());
        args.push("--file".into());
        args.push(tmp.to_string_lossy().into_owned());
        if !scope.trim().is_empty() {
            args.push("--scope".into());
            args.push(scope.trim().to_string());
        }
        let result = run_cli(&args, mode);
        let _ = std::fs::remove_file(&tmp);
        result
    })
    .await
    .map_err(|e| format!("扫描任务意外中断：{e}"))?
}

/// Scan a file the user dropped/picked. `mode` is "candidates"
/// (`scan --file`) or "ledger" (`--ledger <path> scan` + the caller
/// may also verify). Read-only either way.
#[tauri::command]
async fn scan_file(
    path: String,
    mode: String,
    scope: String,
    lang: String,
) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !Path::new(&path).is_file() {
            return Err(format!("读不到这个文件，可能它已经被移动或删除了：{path}"));
        }
        let mut args = base_args(&lang);
        if mode == "ledger" {
            args.push("--ledger".into());
            args.push(path.clone());
            args.push("scan".into());
        } else {
            args.push("scan".into());
            args.push("--file".into());
            args.push(path.clone());
        }
        if !scope.trim().is_empty() {
            args.push("--scope".into());
            args.push(scope.trim().to_string());
        }
        run_cli(&args, &mode)
    })
    .await
    .map_err(|e| format!("扫描任务意外中断：{e}"))?
}

/// Verify a ledger file's hash chain + invariants (tamper fails).
#[tauri::command]
async fn verify_ledger(path: String, lang: String) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if !Path::new(&path).is_file() {
            return Err(format!("读不到这个文件，可能它已经被移动或删除了：{path}"));
        }
        let mut args = base_args(&lang);
        args.push("--ledger".into());
        args.push(path);
        args.push("verify".into());
        run_cli(&args, "ledger")
    })
    .await
    .map_err(|e| format!("校验任务意外中断：{e}"))?
}

/// Run the built-in pollution-scenario demo into a temp dir, then
/// scan + verify the demo ledger so first-time users see real
/// findings without needing their own data.
#[tauri::command]
async fn run_demo(lang: String) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let dir =
            std::env::temp_dir().join(format!("ctxscrub-app-demo-{}-{seq}", std::process::id()));
        let mut args = base_args(&lang);
        args.push("demo".into());
        args.push("--out".into());
        args.push(dir.to_string_lossy().into_owned());
        let result = run_cli(&args, "demo");
        let _ = std::fs::remove_dir_all(&dir);
        result
    })
    .await
    .map_err(|e| format!("演示任务意外中断：{e}"))?
}

#[tauri::command]
async fn run_bench(lang: String) -> Result<RunResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut args = base_args(&lang);
        args.push("bench".into());
        run_cli(&args, "bench")
    })
    .await
    .map_err(|e| format!("基准任务意外中断：{e}"))?
}

#[tauri::command]
async fn pick_file(app: tauri::AppHandle) -> Option<String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("ctxscrub 条目/账本", &["jsonl", "json", "txt", "md"])
        .blocking_pick_file();
    picked.map(|p| p.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_text,
            scan_file,
            verify_ledger,
            run_demo,
            run_bench,
            pick_file
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::DragDrop(drag) = event {
                match drag {
                    DragDropEvent::Enter { .. } | DragDropEvent::Over { .. } => {
                        let _ = window.emit("ctxscrub://drag-state", true);
                    }
                    DragDropEvent::Leave => {
                        let _ = window.emit("ctxscrub://drag-state", false);
                    }
                    DragDropEvent::Drop { paths, .. } => {
                        let _ = window.emit("ctxscrub://drag-state", false);
                        let paths: Vec<String> = paths
                            .iter()
                            .map(|p| p.to_string_lossy().into_owned())
                            .collect();
                        if !paths.is_empty() {
                            let _ = window.emit("ctxscrub://path-dropped", paths);
                        }
                    }
                    _ => {}
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running ctxscrub app");
}
