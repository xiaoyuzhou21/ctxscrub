# pre-commit：上下文扫描 / Context scan as a pre-commit hook

中文在前，English below.

## 中文

候选上下文或账本进仓库之前先扫描：`candidates*.jsonl` 变更时跑
`ctxscrub scan --file`（六规则：数据冒充指令、过期、无来源等），
`ledger.jsonl` 变更时先 `verify` 哈希链再 `scan`。有发现（退出码 1）
或账本被篡改（退出码 4）都让提交失败。

前提：PATH 上有 ctxscrub（`cargo install ctxscrub`，或从
[Releases](https://github.com/xiaoyuzhou21/ctxscrub/releases) 下载预构建包）。
钩子只是一个小 shell 脚本，不下载、不安装；ctxscrub 不在 PATH 时
明确报错（退出码 2），不会假装通过。

```yaml
# .pre-commit-config.yaml（rev 换成最新 tag）
repos:
  - repo: https://github.com/xiaoyuzhou21/ctxscrub
    rev: v0.1.1
    hooks:
      - id: ctxscrub-scan
```

然后 `pre-commit install`。文件名不叫 `candidates*.jsonl` /
`ledger.jsonl` 的，用 `files:` 在你自己的配置里覆盖匹配规则。

CI 里同款门禁见
[guardvet 的 CI 模板包](https://github.com/xiaoyuzhou21/guardvet/tree/main/examples/ci)。

## English

Scan context candidates or the ledger before they land in the repo:
`candidates*.jsonl` changes run `ctxscrub scan --file` (six rules:
instruction-from-data, expired, unsourced, ...); `ledger.jsonl`
changes run `verify` (hash chain) then `scan`. Findings (exit 1) or a
tampered ledger (exit 4) fail the commit.

Requires `ctxscrub` on PATH (`cargo install ctxscrub`, or a prebuilt
binary from [Releases](https://github.com/xiaoyuzhou21/ctxscrub/releases)).
The hook is a small shell script; it downloads and installs nothing,
and fails loudly (exit 2) if ctxscrub is missing.

```yaml
# .pre-commit-config.yaml (use the latest tag for rev)
repos:
  - repo: https://github.com/xiaoyuzhou21/ctxscrub
    rev: v0.1.1
    hooks:
      - id: ctxscrub-scan
```

Then `pre-commit install`. If your files are named differently,
override `files:` in your own config.

Same gate in CI: [guardvet's CI template pack](https://github.com/xiaoyuzhou21/guardvet/tree/main/examples/ci).
