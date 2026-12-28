//! ctxscrub — cross-framework context governance for agents.
//!
//! Not a memory store: a governance layer. Every entry that enters the
//! ledger is forced through a write gate (provenance: source, TTL,
//! scope, kind Instr/Fact/Hypo/ToolData), recorded in an append-only
//! hash-chained event ledger (assert / retract / supersede / promote),
//! and can be revoked with dependency cascade invalidation. A six-rule
//! scan audits candidate context sets; snapshot / verify / explain make
//! the active set deterministic and auditable.

#![forbid(unsafe_code)]

pub mod i18n;
pub mod json;
pub mod ledger;
pub mod mcp;
pub mod sha256;
pub mod timeutil;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");
