# OuterTyping

一款专为 Windows 游戏设计的**极简、美观、反作弊友好、零性能损耗**的外部悬浮中文输入工具（Rust + 原生 Win32 + Win11 DWM）。

彻底解决游戏内无法调出中文输入法、候选框错位、切中文导致 WASD 吞键或游戏崩溃等兼容性问题。

---

## 核心特性

- **Spotlight 风格悬浮输入框**：支持 Windows 11 原生圆角、暗黑半透明玻璃质感、按钮 Hover 反馈、Per-Monitor DPI v2 多屏自适应，并支持**自由拖拽并记住位置**。
- **反作弊安全边界**：
  - **零 DLL 注入、零内存读写、零渲染管线 Hook、零全局键盘钩子（`WH_KEYBOARD_LL`）**。
  - 使用 Windows 官方 `RegisterHotKey` 唤出；内置**纯剪贴板安全模式**（零 `SendInput`），兼容各类严格内核反作弊游戏。
- **真正零性能损耗**：
  - 纯原生 Win32 消息循环（`GetMessageW`），常驻内存 **2 ~ 5 MB**，隐藏时 **0% CPU、0% GPU**，无浏览器/WebView 进程，不影响高刷与 VRR（G-Sync / FreeSync）。
- **剪贴板始终兜底 + IME 拼写保护**：
  - 按 `Enter` 或点击「发送」后，先写入剪贴板并保留内容，再自动切回游戏执行粘贴；即使游戏拦截自动粘贴，直接手动 `Ctrl+V` 即可兜底。
  - 自动检测中文输入法拼写状态（`WM_IME_STARTCOMPOSITION`），候选框打开时按 `Enter / Esc / ↑↓` 不会误触发提交或关闭。
- **完整输入体验闭环**：
  - 默认支持**唤出自动切中文**、**关闭自动切回英文**（防 WASD 吞键）。
  - 支持 `↑ / ↓` 翻看最近 30 条输入历史。
  - 托盘右键支持：**三种发送模式切换、配置热重载、开机自启动、一键以管理员权限重启（适配提权游戏）、重置窗口位置**。

---

## 使用说明

> **提示**：由于不注入游戏图形管线，请将游戏设置为**无边框窗口化（Borderless Windowed）**或窗口模式，以确保悬浮输入框能正常置顶显示。

1. 从 GitHub Actions / Releases 下载 `OuterTyping.exe` 直接运行（单文件免安装，托盘常驻）。
2. 在游戏内打开聊天框后，按下全局热键（默认 **`Alt + ~`**，避开 `Alt + Enter` 全屏快捷键）唤出悬浮输入框。
3. 正常使用任意系统中文输入法打字：
   - **`Enter` / 点击「发送」**：写入剪贴板 → 隐藏窗口 → 归还游戏焦点 → 等待修饰键释放后自动粘贴。
   - **`Esc` / 点击外部**：取消输入并隐藏窗口（不修改剪贴板）。
   - **`↑ / ↓`**：切换历史输入记录。
   - **拖动边缘**：自由调整输入框位置并自动记忆。
   - **点击模式标签**（`Ctrl+V` / `仅复制` / `逐字输入`）：快捷切换发送策略。
4. 右键系统托盘图标可进行全部设置管理或热重载 `config.toml`。

---

## 配置项（`config.toml`）

首次运行会在 `.exe` 同级目录（或 `%APPDATA%\OuterTyping\`）自动生成 `config.toml`：

```toml
hotkey = "Alt+~"           # 支持 Alt/Ctrl/Shift/Win + ~/Space/Enter/A-Z/F1-F12
send_mode = "paste"        # "paste" | "copy_only" | "unicode_type"
auto_enter = false         # 粘贴后自动补发一次回车
switch_zh_on_open = true   # 唤出输入框时自动切中文输入法
switch_en_on_close = true  # 切回游戏时自动将游戏窗口切回英文输入法
paste_delay_ms = 80        # 归还游戏焦点后等待粘贴的延迟（毫秒）
key_interval_ms = 15       # 按键按下/抬起间隔（毫秒）
enter_delay_ms = 50        # 自动回车前的延迟（毫秒）
unicode_char_delay_ms = 8  # 逐字输入模式字符间隔（毫秒）
width = 560                # 逻辑宽度（96 DPI 基准）
height = 56                # 逻辑高度（96 DPI 基准）
# pos_x / pos_y 拖动后自动记录，删除或在托盘点「重置输入框位置」即可恢复居中
```

---

## 本地构建（Windows）

```bash
cargo build --release --target x86_64-pc-windows-msvc
```

编译产物位于 `target/x86_64-pc-windows-msvc/release/OuterTyping.exe`（自动嵌入图标、版本信息与 ComCtl32 v6 Manifest）。

## License

MIT
