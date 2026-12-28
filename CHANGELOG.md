# Changelog / 更新日志


## [Unreleased]

- 规范页补版本化承诺、英文摘要与 vet 规范套件互引；中英 README 顶部加套件入口。仅文档。
  Spec page gains versioning promise, English summary and vet-suite cross-links; README (zh/en) links the suite. Docs only.

## 0.1.1 — 2026-12-28

- 修复英文 locale 机器（如 macOS/Windows CI）上测试与发布 smoke
  断言中文界面的问题：界面按设计随系统语言切换，测试固定
  `CTXSCRUB_LANG=zh` 并新增 en/zh locale 回归测试，CI/Release
  smoke 改用 `--lang zh` 验中文帮助。功能行为不变。
- Fix tests and release smoke asserting Chinese UI on
  English-locale machines (e.g. macOS/Windows CI): the UI follows
  the system locale by design, so tests now pin
  `CTXSCRUB_LANG=zh` with a new en/zh locale regression test, and
  CI/release smoke checks Chinese help via `--lang zh`. No
  functional behaviour change.

## 0.1.0 — 2026-12-28

首版。跨框架上下文治理中间件：不是记忆库，是治理层。
First release. Cross-framework context governance: not a memory
store, a governance layer.

- Provenance schema（ctxscrub/1）：类型 instr/fact/hypo/tooldata、
  来源 kind+ref、作用域 scope、显式 TTL，缺一不入账。
- 写入闸门：数据冒充指令、推测冒充事实、摘要冒充来源、跨作用域
  依赖默认全部拒绝（退出码 3），无绕过参数。
- 可撤销账本：append-only 哈希链事件（assert/retract/supersede/
  promote），状态推导，撤销依赖级联失效，篡改 verify 必失败。
- 六规则扫描验收（账本有效集 + 外部候选集），snapshot/verify/
  explain，demo 污染场景，bench 合成标注基准。
- 实测诚实标注：元数据齐全召回/精确率 100%/100%（关键词基线
  召回 16.7%），硬场景 33.3%/25.0%，瓶颈在入账打标（BENCH.md）。
- 零依赖 Rust，中文默认（`--lang en`），MCP over stdio + Skill，
  五平台 Release + SHA256SUMS，一键安装 install.sh/install.ps1。
