# Changelog / 更新日志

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
