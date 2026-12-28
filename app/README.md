# ctxscrub 桌面版（Tauri v2）

给不用命令行的人准备的 ctxscrub：双击打开，把要喂给 AI 的上下文条目
粘贴进来（或把候选条目文件 / 账本文件拖进窗口），六规则扫描验收：
过期、已被取代仍在喂、无来源、数据冒充指令、注入句、跨作用域。
界面中文默认，右上角可切英文。本地运行，不上传，不改你的文件。

- **粘贴体检**：JSONL（每行一个 JSON，含 `id/kind/text/scope/source`）
  原样扫描；纯文本每行按「低信任外部数据」包装，查注入句，界面会明说。
- **文件体检**：候选条目 `.jsonl` 走 `scan --file`；账本 `ledger.jsonl`
  走账本扫描，还可单独「校验账本」查哈希链（篡改必失败）。
- **演示 / bench**：内置污染场景演示与合成基准，一键看真实发现与诚实数字。

桌面版没有自己实现检查逻辑，只是一个壳：调用打包在 App 里的 ctxscrub
CLI（sidecar）跑 `--json --lang zh|en scan/verify/demo/bench`，展示退出码、
结构化发现列表与原始输出。检查范围与 CLI 完全一致。

## 下载（普通用户下这个）

到仓库 [Releases](https://github.com/xiaoyuzhou21/ctxscrub/releases) 最新版同一页下载：
macOS（Apple 芯片）下 `.dmg`，Windows 下 `-setup.exe`（或 `.msi`），
Linux 下 `.deb`（Debian/Ubuntu）或 `.AppImage`（其他发行版）。
`tar.gz`/`zip` 是开发者/命令行版，普通用户不用下。
下载后用同页 `SHA256SUMS.txt` 核对校验和（覆盖全部资产）。

## 未签名，先说清楚（首次打开步骤）

这个 App **没有买代码签名证书**，第一次打开大概率被系统拦一下：

- **macOS**（`.dmg`）：只做了 ad-hoc 签名，未公证。右键点 App →
  「打开」→ 弹窗里再点「打开」；还不行去「系统设置 → 隐私与安全性」
  点「仍要打开」。只需要做一次。Intel Mac 暂未覆盖。
- **Windows**（`-setup.exe` / `.msi`）：SmartScreen 弹提示时点
  「更多信息」→「仍要运行」。
- **Linux**：`.AppImage` 先 `chmod +x` 再运行；`.deb` 用包管理器安装，
  依赖系统 `libwebkit2gtk-4.1-0`。

只从本仓库 Releases 下载，并核对 `SHA256SUMS.txt`。

## 自己构建 / CI

```bash
cargo build --release   # 仓库根目录构建 CLI（成为 App 里的 sidecar）
mkdir -p app/src-tauri/binaries
cp target/release/ctxscrub "app/src-tauri/binaries/ctxscrub-$(rustc -vV | sed -n 's/^host: //p')"
npm install --global "@tauri-apps/cli@^2"
cd app && tauri build
```

GUI 二进制叫 `ctxscrub-app`（与 sidecar `ctxscrub` 同目录不撞名）；
版本号在 `src-tauri/Cargo.toml` 与 `tauri.conf.json` 两处保持一致，
且与根 `Cargo.toml` / Release tag 一致（发版 workflow 会校验，不一致即失败）。

发版闸门：推 `v*` tag 时 `.github/workflows/release.yml` 同时构建 CLI
五平台压缩包与 App 三平台安装包，**同 Release 同页**发布；资产不齐
（缺任一 dmg/setup.exe/msi/deb/AppImage 或 CLI 包）workflow 直接失败，
不发布半成品。`.github/workflows/app.yml` 只做手动构建测试（产出
workflow artifact），不再单独发 App Release 页。

安全：CLI 用 argv 数组调用不拼 shell；前端权限只开 `core:default` +
`dialog:default`；动态文本全部 HTML 转义；App 不联网、不收集数据。

---

# ctxscrub Desktop (Tauri v2) — English

For people who don't use a terminal: paste candidate context entries
(JSONL scanned as-is; plain text wrapped as low-trust external data),
or drop a candidates file / `ledger.jsonl`, and get the six-rule scan
(expired, superseded-still-fed, no source, instruction-from-data,
injection, cross-scope). Chinese by default, EN toggle top-right.
Local only, nothing uploaded, your files are never modified. It is a
shell around the bundled ctxscrub CLI sidecar; coverage matches the CLI.

Download from the latest Release page (same page as the CLI):
`.dmg` for macOS (Apple Silicon), `-setup.exe`/`.msi` for Windows,
`.deb`/`.AppImage` for Linux. `tar.gz`/`zip` are the developer/CLI
builds. Verify against the page's `SHA256SUMS.txt` (covers all assets).
Unsigned/not notarized: macOS right-click → Open; Windows SmartScreen
→ More info → Run anyway. Intel Macs are not covered yet.

Release gate: pushing a `v*` tag builds CLI archives and app
installers and publishes them on **one** Release page; if any asset
is missing the workflow fails instead of publishing a partial page.
`app.yml` is manual build-test only and never publishes a separate
app release.
