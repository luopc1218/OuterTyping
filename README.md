<div align="center">

<img src="assets/logo.svg" alt="OuterTyping Logo" width="84" height="84" />

# OuterTyping

**反作弊友好、零性能损耗的 Windows 游戏外部中文输入栏**

*Anti-cheat friendly, zero-overhead floating IME input bar for Windows games — built with Rust & native Win32.*

[![Build Status](https://img.shields.io/github/actions/workflow/status/luopc1218/OuterTyping/build.yml?branch=main&style=flat-square&label=Windows%20Build)](https://github.com/luopc1218/OuterTyping/actions/workflows/build.yml)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011-0078D6?style=flat-square&logo=windows)](https://github.com/luopc1218/OuterTyping)
[![Language](https://img.shields.io/badge/Built%20with-Rust%20%2B%20Win32-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![Memory](https://img.shields.io/badge/Memory-~3%20MB-2ea44f?style=flat-square)](#反作弊与性能边界)
[![License](https://img.shields.io/github/license/luopc1218/OuterTyping?style=flat-square)](LICENSE)

[核心特性](#-核心特性) •
[界面与模式](#-界面与发送模式) •
[反作弊与性能](#-反作弊与性能边界) •
[快速开始](#-快速开始) •
[配置说明](#-配置说明) •
[常见问题](#-常见问题)

</div>

---

<div align="center">
  <img src="assets/preview-overlay.png" alt="OuterTyping 游戏内悬浮中文输入预览" width="100%" />
  <br />
  <sub>按下 <code>Alt + ~</code> 在无边框游戏画面上方唤出置顶输入框，原生兼容任意中文输入法，回车即复制并粘贴，剪贴板始终保留兜底。</sub>
</div>

---

## 💡 为什么需要 OuterTyping？

许多海外联机游戏、老游戏或独立游戏在中文输入上存在顽疾：无法调出输入法、候选框错位、打字导致游戏卡顿/崩溃，或是切中文后忘记切回导致 `WASD` 被输入法吞键。

| 方案对比 | 传统游戏内输入法 | 内存注入 / Hook 工具 | Electron / Tauri 悬浮工具 | **OuterTyping** |
| :--- | :---: | :---: | :---: | :---: |
| **兼容各类中文输入法** | 视游戏引擎而定 | 依赖适配 | ✅ | **✅ 原生 Win32 100% 兼容** |
| **反作弊安全性** | ✅ | ❌ 极易拦截/封号 | ⚠️ 视实现而定 | **✅ 零注入 / 零 Hook / 可纯剪贴板** |
| **后台资源占用** | 无 | 低 | ❌ 80~200 MB + GPU 进程 | **✅ ~3 MB 内存 · 0% CPU/GPU** |
| **对高刷 / VRR 帧率影响** | 无 | 中 | ⚠️ 易引发微卡顿 | **✅ 零影响（隐藏时不参与合成）** |
| **单文件免安装体积** | - | 小 | ❌ 10~100 MB | **✅ < 1 MB** |

---

## ✨ 核心特性

- **Spotlight 风格悬浮交互**：原生 Win11 圆角、暗黑半透明玻璃质感、Hover 反馈与 Per-Monitor DPI v2 多屏自适应，支持**边缘拖拽并记忆位置**。
- **剪贴板始终兜底**：按 `Enter` 或点击「发送」后，先将文本写入系统剪贴板并**永久保留**，再归还游戏焦点执行粘贴；即便遇到拦截自动粘贴的游戏，顺手按一下 `Ctrl + V` 即可发送。
- **IME 拼写态保护**：自动监听 `WM_IME_STARTCOMPOSITION` / `WM_IME_ENDCOMPOSITION`，中文选词期间按 `Enter`、`Esc` 或 `↑ / ↓` 不会误触发提交或关闭。
- **中英文输入法闭环**：支持**唤出输入框自动切中文**、**关闭返回游戏自动切英文**，从根源告别 `WASD` 吞键。
- **历史记录与快捷控制**：`↑ / ↓` 翻看最近 30 条发送记录；托盘右键支持**配置热重载**、**开机自启动**、**一键以管理员权限重启**、**重置窗口位置**。

---

## 🎛 界面与发送模式

<div align="center">
  <img src="assets/preview-tray.png" alt="OuterTyping 三种发送模式与系统托盘菜单" width="100%" />
</div>

点击输入框内的模式标签或托盘菜单，可随时在三种模式间切换：

| 模式 | 配置值 | 工作方式 | 适用场景 |
| :--- | :--- | :--- | :--- |
| **自动粘贴（推荐）** | `paste` | 复制 → 归还焦点 → 等待修饰键释放 → 硬件扫描码 `Ctrl+V` | 绝大多数游戏（默认首选） |
| **纯剪贴板安全模式** | `copy_only` | 复制 → 归还焦点（**零 `SendInput`**） | Riot Vanguard 等极端内核反作弊游戏，手动 `Ctrl+V` |
| **逐字输入兜底** | `unicode_type` | 复制 → 归还焦点 → `KEYEVENTF_UNICODE` 逐字输入 | 禁用了 `Ctrl+V` 粘贴的老游戏或特殊聊天框 |

---

## 🛡️ 反作弊与性能边界

OuterTyping 从架构设计上严格遵守游戏安全红线与零开销原则：

- **绝对不做**：
  - ❌ 不注入 DLL，不 Hook DirectX / Vulkan / OpenGL 渲染管线
  - ❌ 不调用 `OpenProcess` 或读写任何游戏进程内存
  - ❌ 不安装任何内核驱动
  - ❌ 不使用全局低级键盘钩子（`WH_KEYBOARD_LL`），仅使用 Windows 官方 `RegisterHotKey`
- **极致性能**：
  - 主线程阻塞在原生 Win32 `GetMessageW` 消息循环上，窗口隐藏（`SW_HIDE`）时 **0% CPU、0% GPU**，不干扰全屏优化（MPO）与 G-Sync / FreeSync。

---

## 🚀 快速开始

### 1. 下载运行

前往 [**GitHub Actions**](https://github.com/luopc1218/OuterTyping/actions/workflows/build.yml)（或 [Releases](https://github.com/luopc1218/OuterTyping/releases)）下载最新的 `OuterTyping.exe`，双击即可在右下角系统托盘静默运行（单文件免安装）。

> **重要提示**：由于 OuterTyping 不注入游戏渲染层，请将游戏显示模式设为 **无边框窗口化（Borderless Windowed）** 或窗口模式，以确保悬浮输入框正常置顶。

### 2. 快捷键速查

| 操作 | 快捷键 / 交互 | 说明 |
| :--- | :--- | :--- |
| **唤出 / 隐藏输入框** | `Alt + ~` | 默认避开 `Alt + Enter` 全屏切换，可在配置中自定义 |
| **确认并发送** | `Enter` 或点击「发送」 | 复制并按当前模式发送（中文选词中不误触发） |
| **取消并关闭** | `Esc` 或点击外部 | 隐藏窗口并归还焦点，不覆盖剪贴板 |
| **翻看历史记录** | `↑` / `↓` | 循环查看最近 30 条发送过的文本 |
| **全选文本** | `Ctrl + A` | 选中当前输入框内所有文字 |
| **切换发送模式** | 点击模式标签 | 快速在 `Ctrl+V` / `仅复制` / `逐字输入` 间循环 |
| **调整窗口位置** | 拖拽输入框空白边缘 | 自动记忆位置；托盘菜单可一键重置居中 |

---

## ⚙️ 配置说明

首次运行会在 `OuterTyping.exe` 同级目录（无写权限时回退至 `%APPDATA%\OuterTyping\`）自动生成 `config.toml`。修改后可在托盘右键点击 **「重新加载配置」** 即时生效，无需重启：

<details>
<summary>点击展开完整 <code>config.toml</code> 默认配置</summary>

```toml
# OuterTyping 配置文件
# hotkey 示例: "Alt+~", "Ctrl+~", "Alt+Space", "Alt+T", "Ctrl+Shift+T"
# send_mode 可选: "paste" (复制+Ctrl+V), "copy_only" (仅复制), "unicode_type" (逐字输入)

hotkey = "Alt+~"
send_mode = "paste"
auto_enter = false          # 粘贴后自动补发一次回车
switch_zh_on_open = true    # 唤出输入框时自动切中文输入法
switch_en_on_close = true   # 切回游戏时自动将游戏窗口切回英文输入法
paste_delay_ms = 80         # 归还游戏焦点后等待粘贴的延迟（毫秒）
key_interval_ms = 15        # 按键按下/抬起间隔（毫秒）
enter_delay_ms = 50         # 自动回车前的延迟（毫秒）
unicode_char_delay_ms = 8   # 逐字输入模式字符间隔（毫秒）
width = 560                 # 逻辑宽度（96 DPI 基准）
height = 56                 # 逻辑高度（96 DPI 基准）
# pos_x / pos_y 拖拽后自动保存，删除或在托盘点「重置输入框位置」即可恢复居中
```

</details>

---

## 🔨 本地构建

需要 Windows 环境与 Rust 工具链（`x86_64-pc-windows-msvc`）：

```bash
git clone https://github.com/luopc1218/OuterTyping.git
cd OuterTyping
cargo build --release --target x86_64-pc-windows-msvc
```

编译产物位于 `target/x86_64-pc-windows-msvc/release/OuterTyping.exe`（通过 `build.rs` 自动嵌入应用图标、版本信息及 ComCtl32 v6 Manifest）。

---

## ❓ 常见问题

<details>
<summary><b>游戏里按下热键后输入框没有浮在画面最上方？</b></summary>

请检查游戏视频设置，将显示模式从「独占全屏（Exclusive Fullscreen）」改为 **「无边框窗口化（Borderless Windowed）」**。在 Windows 11 + DX12/Vulkan 下，无边框窗口化的延迟与帧率表现已与独占全屏基本一致。
</details>

<details>
<summary><b>文字已经复制到剪贴板，但没有自动粘贴进游戏？</b></summary>

常见原因有两种：
1. **游戏以管理员权限运行**：受 Windows UIPI 安全机制限制，普通权限程序无法向管理员权限窗口发送按键。请右键托盘点击 **「以管理员权限重启」**。
2. **游戏内核反作弊拦截了软件模拟按键**：直接手动按一次物理 `Ctrl + V` 即可发送（剪贴板已为你保留内容），并建议在托盘切换为「纯剪贴板安全模式」。
</details>

<details>
<summary><b>Windows Defender / 杀毒软件提示未知发布者？</b></summary>

由于开源个人项目未购买商业 EV 代码签名证书，Windows SmartScreen 首次运行时可能会提示「保护了你的电脑」。你可以点击「仍要运行」，或直接拉取源码在本地通过 `cargo build --release` 自行编译。
</details>

---

## 📄 License

本项目基于 [MIT License](LICENSE) 开源。欢迎提交 Issue 或 Pull Request！
