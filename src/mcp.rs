//! MCP server over stdio (JSON-RPC 2.0, newline-delimited).
//! Tools: ctx_assert, ctx_query_active, ctx_retract, ctx_supersede,
//! ctx_promote, ctx_scan, ctx_snapshot, ctx_explain, ctx_verify.
//! Every write goes through the same gate as the CLI; there is no
//! force/bypass parameter anywhere.

use crate::json::{parse, Value};
use crate::ledger::*;
use crate::timeutil::{now_unix, parse_ttl};
use std::io::{BufRead, Write};
use std::path::Path;

fn obj_schema(props: Vec<(&str, Value)>, required: Vec<&str>) -> Value {
    Value::obj(vec![
        ("type", Value::s("object")),
        ("properties", Value::obj(props)),
        (
            "required",
            Value::Arr(required.into_iter().map(Value::s).collect()),
        ),
        ("additionalProperties", Value::Bool(false)),
    ])
}
fn string(desc: &str) -> Value {
    Value::obj(vec![
        ("type", Value::s("string")),
        ("description", Value::s(desc)),
    ])
}
fn tool(name: &str, desc: &str, schema: Value, read_only: bool) -> Value {
    Value::obj(vec![
        ("name", Value::s(name)),
        ("description", Value::s(desc)),
        ("inputSchema", schema),
        (
            "annotations",
            Value::obj(vec![
                ("readOnlyHint", Value::Bool(read_only)),
                ("destructiveHint", Value::Bool(false)),
            ]),
        ),
    ])
}

fn entry_props() -> Vec<(&'static str, Value)> {
    vec![
        ("kind", string("instr|fact|hypo|tooldata")),
        ("text", string("entry text")),
        ("scope", string("project/scope name, or global")),
        (
            "source_kind",
            string("system|developer|user|tool|web|file|agent|summary"),
        ),
        ("source_ref", string("mandatory provenance reference")),
        (
            "ttl",
            string("e.g. 30m, 12h, 7d, or never — explicit choice required"),
        ),
        ("id", string("optional stable id (never reused)")),
        (
            "deps",
            Value::obj(vec![
                ("type", Value::s("array")),
                ("items", Value::obj(vec![("type", Value::s("string"))])),
                ("description", Value::s("entry ids this depends on")),
            ]),
        ),
        (
            "confidence",
            Value::obj(vec![
                ("type", Value::s("number")),
                ("description", Value::s("0..1, mandatory for hypo")),
            ]),
        ),
        (
            "allow_cross_scope",
            Value::obj(vec![
                ("type", Value::s("boolean")),
                (
                    "description",
                    Value::s("record a cross-scope dependency explicitly"),
                ),
            ]),
        ),
    ]
}

fn tool_defs() -> Value {
    let req = vec!["kind", "text", "scope", "source_kind", "source_ref", "ttl"];
    Value::Arr(vec![
        tool(
            "ctx_assert",
            "Assert a context entry through the write gate: kind (instr|fact|hypo|tooldata), source, scope and explicit TTL are mandatory. instr only from system/developer/user; fact never from agent/summary. Gate rejections are returned, never bypassed.",
            obj_schema(entry_props(), req.clone()),
            false,
        ),
        tool(
            "ctx_supersede",
            "Assert a new entry that supersedes an old one (old stays in the ledger, marked superseded; dependents of the old cascade-invalidate).",
            obj_schema(
                {
                    let mut p = entry_props();
                    p.push(("supersedes", string("id of the entry being replaced")));
                    p
                },
                {
                    let mut r = req.clone();
                    r.push("supersedes");
                    r
                },
            ),
            false,
        ),
        tool(
            "ctx_query_active",
            "Query active entries only (not expired/retracted/superseded/invalidated), optionally filtered by scope (global always included) and kind. Assemble context from this, never from raw history.",
            obj_schema(
                vec![
                    ("scope", string("scope filter")),
                    ("kind", string("instr|fact|hypo|tooldata filter")),
                ],
                vec![],
            ),
            true,
        ),
        tool(
            "ctx_retract",
            "Retract an entry with a reason; dependents cascade-invalidate. Returns the cascade list.",
            obj_schema(
                vec![("id", string("entry id")), ("reason", string("why")), ("by", string("who"))],
                vec!["id", "reason"],
            ),
            false,
        ),
        tool(
            "ctx_promote",
            "Promote a hypo to fact. Evidence reference is mandatory.",
            obj_schema(
                vec![("id", string("hypo entry id")), ("evidence", string("evidence reference"))],
                vec!["id", "evidence"],
            ),
            false,
        ),
        tool(
            "ctx_scan",
            "Six-rule pollution scan (superseded/expired/injection/instruction_from_data/cross_scope/no_source) over the ledger's active set, or over a candidate entries array about to be fed to a model.",
            obj_schema(
                vec![
                    ("scope", string("assembly scope")),
                    (
                        "candidates",
                        Value::obj(vec![
                            ("type", Value::s("array")),
                            ("items", Value::obj(vec![("type", Value::s("object"))])),
                            ("description", Value::s("foreign candidate entries to scan instead of the ledger")),
                        ]),
                    ),
                ],
                vec![],
            ),
            true,
        ),
        tool(
            "ctx_snapshot",
            "Deterministic snapshot of the active set for a scope (JSON with digest, or Markdown context pack with untrusted tooldata quarantined).",
            obj_schema(
                vec![
                    ("scope", string("scope")),
                    ("format", string("json|md")),
                ],
                vec!["scope"],
            ),
            true,
        ),
        tool(
            "ctx_explain",
            "Explain one entry: provenance, derived status, TTL remaining, deps, dependents, cascade if retracted, supersede chain.",
            obj_schema(vec![("id", string("entry id"))], vec!["id"]),
            true,
        ),
        tool(
            "ctx_verify",
            "Verify the ledger hash chain and gate invariants. Tampering fails closed.",
            obj_schema(vec![], vec![]),
            true,
        ),
    ])
}

fn build_entry(args: &Value, state: &State, now: i64) -> Result<Entry, String> {
    let s = |k: &str| {
        args.get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let ttl_raw = s("ttl");
    if ttl_raw.is_empty() {
        return Err("gate: ttl is mandatory (e.g. 7d or never)".into());
    }
    let mut entry = Entry {
        id: s("id"),
        kind: s("kind"),
        text: s("text"),
        scope: s("scope"),
        source_kind: s("source_kind"),
        source_ref: s("source_ref"),
        created_at: now,
        ttl_secs: parse_ttl(&ttl_raw)?,
        confidence: args.get("confidence").and_then(|v| v.as_f64()),
        deps: args
            .get("deps")
            .and_then(|d| d.as_arr())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(|t| t.to_string()))
                    .collect()
            })
            .unwrap_or_default(),
    };
    if entry.id.is_empty() {
        entry.id = auto_id(&entry, state.events);
    }
    Ok(entry)
}

fn call_tool(ledger: &Path, name: &str, args: &Value) -> Result<Value, String> {
    let now = now_unix();
    match name {
        "ctx_assert" | "ctx_supersede" => {
            ensure_init(ledger, now)?;
            let state = load(ledger)?;
            let entry = build_entry(args, &state, now)?;
            let allow = args
                .get("allow_cross_scope")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let problems = gate(&entry, &state, now, allow);
            if !problems.is_empty() {
                return Err(format!("write gate rejected: {}", problems.join("; ")));
            }
            let supersedes = args.get("supersedes").and_then(|v| v.as_str());
            if name == "ctx_supersede" && supersedes.is_none() {
                return Err("supersedes is required".into());
            }
            let mut pairs = vec![
                (
                    "op",
                    Value::s(if supersedes.is_some() {
                        "supersede"
                    } else {
                        "assert"
                    }),
                ),
                ("ts", Value::i(now)),
                ("entry", entry.to_value()),
            ];
            if let Some(old) = supersedes {
                pairs.push(("supersedes", Value::s(old)));
            }
            let head = append(ledger, Value::obj(pairs))?;
            let state = load(ledger)?;
            let cascade = supersedes
                .map(|o| state.cascade(o, now))
                .unwrap_or_default();
            Ok(Value::obj(vec![
                ("ok", Value::Bool(true)),
                ("id", Value::s(&entry.id)),
                ("ledger_head", Value::s(&head)),
                (
                    "cascade_invalidated",
                    Value::Arr(cascade.iter().map(|c| Value::s(c)).collect()),
                ),
            ]))
        }
        "ctx_query_active" => {
            let state = load(ledger)?;
            let scopes = args
                .get("scope")
                .and_then(|v| v.as_str())
                .map(|s| vec![s.to_string()]);
            let act = state.active(
                now,
                scopes.as_deref(),
                args.get("kind").and_then(|v| v.as_str()),
            );
            let entries: Vec<Value> = act.iter().map(|st| entry_view(&state, st, now)).collect();
            Ok(Value::obj(vec![
                ("count", Value::u(entries.len() as u64)),
                ("entries", Value::Arr(entries)),
            ]))
        }
        "ctx_retract" => {
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("id required")?;
            let state = load(ledger)?;
            if !state.entries.contains_key(id) {
                return Err(format!("unknown id: {id}"));
            }
            let cascade = state.cascade(id, now);
            let head = append(
                ledger,
                Value::obj(vec![
                    ("op", Value::s("retract")),
                    ("ts", Value::i(now)),
                    ("id", Value::s(id)),
                    (
                        "reason",
                        Value::s(args.get("reason").and_then(|v| v.as_str()).unwrap_or("")),
                    ),
                    (
                        "by",
                        Value::s(args.get("by").and_then(|v| v.as_str()).unwrap_or("")),
                    ),
                ]),
            )?;
            Ok(Value::obj(vec![
                ("ok", Value::Bool(true)),
                ("retracted", Value::s(id)),
                (
                    "cascade_invalidated",
                    Value::Arr(cascade.iter().map(|c| Value::s(c)).collect()),
                ),
                ("ledger_head", Value::s(&head)),
            ]))
        }
        "ctx_promote" => {
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("id required")?;
            let evidence = args
                .get("evidence")
                .and_then(|v| v.as_str())
                .filter(|s| !s.trim().is_empty())
                .ok_or("gate: evidence is mandatory to promote hypo to fact")?;
            let head = append(
                ledger,
                Value::obj(vec![
                    ("op", Value::s("promote")),
                    ("ts", Value::i(now)),
                    ("id", Value::s(id)),
                    ("evidence", Value::s(evidence)),
                ]),
            )?;
            Ok(Value::obj(vec![
                ("ok", Value::Bool(true)),
                ("promoted", Value::s(id)),
                ("ledger_head", Value::s(&head)),
            ]))
        }
        "ctx_scan" => {
            let scope = args.get("scope").and_then(|v| v.as_str());
            let findings = match args.get("candidates").and_then(|c| c.as_arr()) {
                Some(cands) => scan_candidates(cands, now, scope),
                None => scan_ledger(&load(ledger)?, now, scope),
            };
            Ok(Value::obj(vec![
                ("findings", Value::u(findings.len() as u64)),
                (
                    "items",
                    Value::Arr(findings.iter().map(|f| f.to_value()).collect()),
                ),
            ]))
        }
        "ctx_snapshot" => {
            let scope = args
                .get("scope")
                .and_then(|v| v.as_str())
                .ok_or("scope required")?;
            let state = load(ledger)?;
            let snap = snapshot(&state, now, scope);
            if args.get("format").and_then(|v| v.as_str()) == Some("md") {
                Ok(Value::obj(vec![
                    ("markdown", Value::s(&snapshot_markdown(&snap))),
                    ("digest", snap.get("digest").cloned().unwrap_or(Value::Null)),
                ]))
            } else {
                Ok(snap)
            }
        }
        "ctx_explain" => {
            let id = args
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or("id required")?;
            explain(&load(ledger)?, id, now)
        }
        "ctx_verify" => {
            let state = load(ledger)?;
            Ok(Value::obj(vec![
                ("ok", Value::Bool(true)),
                ("events", Value::u(state.events as u64)),
                ("entries", Value::u(state.entries.len() as u64)),
                ("head", Value::s(&state.head)),
            ]))
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

fn result(id: Value, value: Value) -> Value {
    Value::obj(vec![
        ("jsonrpc", Value::s("2.0")),
        ("id", id),
        ("result", value),
    ])
}
fn error(id: Value, code: i64, message: &str) -> Value {
    Value::obj(vec![
        ("jsonrpc", Value::s("2.0")),
        ("id", id),
        (
            "error",
            Value::obj(vec![
                ("code", Value::i(code)),
                ("message", Value::s(message)),
            ]),
        ),
    ])
}

pub fn serve(ledger: &Path) -> i32 {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let req = match parse(&line) {
            Ok(v) => v,
            Err(e) => {
                let _ = writeln!(out, "{}", error(Value::Null, -32700, &e).to_canonical());
                let _ = out.flush();
                continue;
            }
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let resp = match method {
            "initialize" => result(
                id,
                Value::obj(vec![
                    ("protocolVersion", Value::s("2024-11-05")),
                    (
                        "capabilities",
                        Value::obj(vec![("tools", Value::obj(vec![]))]),
                    ),
                    (
                        "serverInfo",
                        Value::obj(vec![
                            ("name", Value::s("ctxscrub")),
                            ("version", Value::s(crate::VERSION)),
                        ]),
                    ),
                ]),
            ),
            "notifications/initialized" | "notifications/cancelled" => continue,
            "ping" => result(id, Value::obj(vec![])),
            "tools/list" => result(id, Value::obj(vec![("tools", tool_defs())])),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or(Value::obj(vec![]));
                match call_tool(ledger, name, &args) {
                    Ok(v) => result(
                        id,
                        Value::obj(vec![
                            (
                                "content",
                                Value::Arr(vec![Value::obj(vec![
                                    ("type", Value::s("text")),
                                    ("text", Value::s(&v.to_pretty())),
                                ])]),
                            ),
                            ("structuredContent", v),
                            ("isError", Value::Bool(false)),
                        ]),
                    ),
                    Err(e) => result(
                        id,
                        Value::obj(vec![
                            (
                                "content",
                                Value::Arr(vec![Value::obj(vec![
                                    ("type", Value::s("text")),
                                    ("text", Value::s(&e)),
                                ])]),
                            ),
                            ("isError", Value::Bool(true)),
                        ]),
                    ),
                }
            }
            _ => error(id, -32601, &format!("method not found: {method}")),
        };
        let _ = writeln!(out, "{}", resp.to_canonical());
        let _ = out.flush();
    }
    0
}
