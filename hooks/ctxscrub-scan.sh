#!/bin/sh
# ctxscrub-scan — pre-commit 入口：扫描变更的候选文件 / 账本。
# pre-commit entry: scan changed candidate files / ledger.
# 需要 PATH 上有 ctxscrub（cargo install ctxscrub，或从 Releases 下载预构建包）。
# Requires ctxscrub on PATH (cargo install ctxscrub, or a Releases binary).
# candidates*.jsonl 走 scan --file；ledger.jsonl 走 verify + scan（账本目录由文件位置推导）。
# candidates*.jsonl -> scan --file; ledger.jsonl -> verify + scan against that ledger.
set -u
if ! command -v ctxscrub >/dev/null 2>&1; then
  echo "ctxscrub-scan: ctxscrub 不在 PATH 上 / ctxscrub not found on PATH" >&2
  echo "  安装 / install: cargo install ctxscrub  (或 Releases 预构建包 / or a Releases binary)" >&2
  exit 2
fi
status=0
for f in "$@"; do
  case "$f" in
    *ledger.jsonl)
      ctxscrub --ledger "$f" verify || status=$?
      ctxscrub --ledger "$f" scan || status=$?
      ;;
    *)
      ctxscrub scan --file "$f" || status=$?
      ;;
  esac
done
exit "$status"
