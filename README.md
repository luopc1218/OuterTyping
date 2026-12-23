# Game Typebar

一款专为 Windows 游戏设计的**极简、高颜值、反作弊友好、零性能损耗**的悬浮中文输入工具（Rust + 原生 Win32 + Win11 DWM）。

解决游戏内无法调出中文输入法、候选框错位、切中文导致 WASD 吞键或游戏崩溃等兼容性痛点。

---

## 核心特性

- **Spotlight 风格悬浮输入框**：支持 Windows 11 原生圆角、暗黑模式与亚克力毛玻璃，高分屏 Per-Monitor DPI 自适应。
- **反作弊安全边界**：
  - **零 DLL 注入、零内存读写、零渲染管线 Hook、零全局键盘钩子（`WH_KEYBOARD_LL`）**。
  - 使用 Windows 官方 `RegisterHotKey` 唤出；提供**纯剪贴板安全模式**（零 `SendInput`），可安心用于各类严格内核反作弊游戏。
- **真正零性能损耗**：
  - 纯原生 Win32 消息循环（`GetMessageW`），常驻内存 **2 ~ 5 MB**，隐藏时 **0% CPU、0% GPU**，不拉起任何浏览器/WebView 进程，不影响高刷与 VRR（G-Sync / FreeSync）。
- **剪贴板始终兜底**：
  - 按 `Enter` 或点击「发送」后，先写入剪贴板并保留内容，再自动切回游戏执行粘贴；即使某些游戏拦截了自动粘贴，直接手动按一次 `Ctrl+V` 即可发送。
- **贴心细节**：
  - 支持 `↑ / ↓` 翻看最近 30 条输入历史。
  - 三种发送模式一键切换（点击输入框内模式标签或托盘菜单）：
    - `Ctrl+V`（默认）：复制 + 硬件扫描码模拟 `Ctrl+V`
    - `仅复制`：纯剪贴板安全模式，零模拟按键
    - `逐字输入`：`KEYEVENTF_UNICODE` 逐字发送，适配禁用粘贴的老游戏
  - 可选**粘贴后自动回车**、**切回游戏自动切回英文输入法**（防 WASD 吞键）。

---

## 使用说明

> **提示**：由于不注入游戏图形管线，请将游戏设置为**无边框窗口化（Borderless Windowed）**或窗口模式，以确保悬浮输入框能正常置顶显示。

1. 从 GitHub Actions / Releases 下载 `game-typebar.exe` 直接运行（单文件免安装，托盘常驻）。
2. 在游戏内打开聊天框后，按下全局热键（默认 **`Alt + Enter`**）唤出悬浮输入框。
3. 正常使用任意系统中文输入法打字：
   - **`Enter` / 点击「发送」**：写入剪贴板 → 隐藏窗口 → 归还游戏焦点 → 自动粘贴。
   - **`Esc` / 点击外部**：取消输入并隐藏窗口（不修改剪贴板）。
   - **`↑ / ↓`**：切换历史输入记录。
4. 右键右下角系统托盘图标可切换发送模式、开关自动回车 / 自动切英文，或打开 `config.toml` 自定义热键与延迟。

---

## 配置项（`config.toml`）

首次运行会在 `.exe` 同级目录（或 `%APPDATA%\game-typebar\`）自动生成 `config.toml`：

```toml
hotkey = "Alt+Enter"       # 支持 Alt/Ctrl/Shift/Win + Enter/Space/~/A-Z/F1-F12
send_mode = "paste"        # "paste" | "copy_only" | "unicode_type"
auto_enter = false         # 粘贴后自动补发一次回车
switch_en_on_close = true  # 切回游戏时自动将游戏窗口切回英文输入法
paste_delay_ms = 80        # 归还游戏焦点后等待粘贴的延迟（毫秒）
key_interval_ms = 15       # 按键按下/抬起间隔（毫秒）
enter_delay_ms = 50        # 自动回车前的延迟（毫秒）
unicode_char_delay_ms = 8  # 逐字输入模式字符间隔（毫秒）
width = 560                # 逻辑宽度（96 DPI 基准）
height = 56                # 逻辑高度（96 DPI 基准）
```

---

## 本地构建（Windows）

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

编译产物位于 `target/x86_64-pc-windows-msvc/release/game-typebar.exe`。

## License

MIT
