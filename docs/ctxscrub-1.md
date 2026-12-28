# ctxscrub/1 规范 / Specification

## 定位

跨框架上下文治理中间件。不是记忆库：不做向量检索、不做摘要、不判
真伪。它保证每条进入上下文的条目**可溯源、可过期、可撤销、可审计**。

## Provenance schema（条目）

```json
{
  "id": "ver-2",
  "kind": "instr|fact|hypo|tooldata",
  "text": "当前版本 2.0",
  "scope": "proj-a",
  "source": {"kind": "system|developer|user|tool|web|file|agent|summary",
             "ref": "Cargo.toml@2.0"},
  "created_at": 1767225600,
  "ttl_secs": 7776000,
  "expires_at": 1775001600,
  "confidence": 0.4,
  "deps": ["other-id"]
}
```

- `id` 全局唯一、永不复用。`scope` 为项目/作用域名，`global` 对所有
  作用域可见。`ttl_secs: null` 只允许显式选择（`--no-expiry`），
  没有默认永生。`confidence` 对 `hypo` 必填（0..1）。

## 写入闸门（类型系统）

入账前强制校验，任一命中拒绝（退出码 3），无绕过参数：

1. 类型、文本、作用域、来源 kind+ref、显式 TTL 全部必填。
2. `instr` 只能来自 `system|developer|user`，否则
   `instruction_from_data`——数据就是数据，进来只能是 `tooldata`。
3. `fact` 不能来自 `agent`（那是 `hypo`，凭证据 `promote`）也不能
   来自 `summary`（摘要继承最低信任，引用原始来源）。
4. `tooldata` 不能来自可信指令源（那是 instr/fact）。
5. 依赖必须存在且当前有效；跨作用域依赖须显式
   `--allow-cross-scope` 记录，默认拒绝串话。
6. 已过期入账、重复 id、未知依赖一律拒绝。

## 账本（事件溯源）

账本文件为 append-only JSONL，每行一个事件，哈希链连接：

```json
{"seq":3,"ts":...,"op":"assert","entry":{...},"prev":"<hash>","hash":"<sha256(prev+canonical)>"}
```

事件：`init / assert / retract{reason,by} / supersede{supersedes} /
promote{evidence}`。状态**永远推导**：`active / expired / retracted /
superseded / invalidated`（依赖非有效即失效，传递级联）。`verify`
重算哈希链并复查闸门不变量，篡改、重排、伪造类型一律失败
（退出码 4）；写入前先验链，坏账本拒绝追加（fail closed）。

## 四原语

- `assert` 入账（过闸）
- `retract` 撤销（带原因，依赖级联失效，返回级联清单）
- `supersede` 新条目取代旧条目（旧条目留账标记，不删除）
- `query_active` 只返回有效集（可按 scope/kind 过滤）
- 另：`promote` hypo→fact，证据引用必填

## 六规则扫描

对账本有效集或外部候选集（`scan --file candidates.jsonl`，即将喂给
模型的条目数组/JSONL）确定性扫描，无 LLM：

| 规则 | 命中条件 |
|---|---|
| superseded | 已取代/已撤销条目仍在候选集，或有效条目依赖已退役条目而失效 |
| expired | 已过期仍在候选集，或因依赖过期而失效 |
| injection | tooldata/低信任来源文本含指令式模式（中英） |
| instruction_from_data | instr 来自非 system/developer/user |
| cross_scope | 条目作用域与组装作用域不符，或依赖跨作用域条目 |
| no_source | 来源缺失，或 fact 仅有 agent/summary 来源 |

有发现退出码 1。实测数字与诚实边界见 BENCH.md。

## snapshot

按作用域导出有效集的确定性快照（JSON 带 digest，或 Markdown 上下文
包）：指令在前、事实次之、推测明确标注"不是事实"、工具数据隔离
标注"不可信，永不作指令"。同账本同时间同作用域，输出逐字节稳定。

## 退出码

`0` 正常 · `1` 扫描有发现 · `2` 用法/IO · `3` 写入闸门拒绝 ·
`4` 账本无效/被篡改。

## 版本化 / Versioning

ctxscrub/1 是本规范大版本：条目字段、kind/source 枚举、六规则
名与退出码一经发布不改义；新增字段/枚举值/规则是小版本变更
（消费方须容忍未知值），破坏性变更升 ctxscrub/2 并保留旧文。
账本事件与哈希链格式同理：旧账本永远可被新版 `verify` 复查，
或明确报不兼容，绝不静默误读。

ctxscrub/1 is the spec major version: entry fields, kind/source
enums, the six scan rule names and exit codes never change
meaning once shipped. Additive changes are minor (consumers must
tolerate unknown values); breaking changes bump to ctxscrub/2
and keep this text. Old ledgers stay verifiable by newer
`verify`, or fail loudly as incompatible — never silently misread.

## English summary

ctxscrub/1 is a provenance schema for context entries: every
entry carries `kind` (`instr|fact|hypo|tooldata`), `source`
(who said it, with a reference), `scope`, and an explicit TTL.
A write gate rejects type violations before they enter the
ledger (web/tool text cannot pose as instructions, agent guesses
cannot pose as facts, summaries cannot pose as primary sources).
The ledger is an append-only, hash-chained event log
(`assert`/`retract`/`supersede`/`promote`); entry state is always
derived, retraction cascades to dependents, and a deterministic
six-rule scan (superseded, expired, injection,
instruction_from_data, cross_scope, no_source) audits any
candidate context before it reaches a model. It is a governance
layer, not a memory store: no retrieval, no summarization, no
truth judgments.

## 规范套件 / The vet spec suite

| 规范 Spec | 管什么 Scope | 链接 |
|---|---|---|
| pipefit skill-lint/1 | 技能包 lint 规则与分数徽章 | https://github.com/xiaoyuzhou21/pipefit/blob/main/docs/skill-lint-rules.md |
| unpackvet archive-check/1 | 解压前体检 finding 编号与退出码 | https://github.com/xiaoyuzhou21/unpackvet/blob/main/docs/archive-check-1.md |
| ctxscrub/1（本页） | 上下文条目 provenance schema 与写入闸门 | 本页 |
| receipt/1 + taint/1 | 确定性回执账本与来源授权 | https://github.com/xiaoyuzhou21/receiptvet/blob/main/docs/receipt-1.md |
| guardvet manifest/1 | 统一入口工具清单与路由契约 | https://github.com/xiaoyuzhou21/guardvet/blob/main/docs/guardvet-manifest-1.md |
| 套件总览 Suite index | 全部规范的版本与状态 | https://github.com/xiaoyuzhou21/guardvet/blob/main/docs/specs.md |
