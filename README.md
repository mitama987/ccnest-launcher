# ccnest-launcher

Tray-resident global hotkey launcher for [Claude Code](https://docs.anthropic.com/claude/claude-code), and a companion to [`ccnest`](https://github.com/mitama987/ccnest).

`ccnest-launcher` does **one thing**: while it lives in the system tray, pressing **`Ctrl+Alt+C`** anywhere in Windows opens a fresh Windows Terminal window running `claude` in your home directory. All the *in-terminal* multiplexer-like keybindings from ccnest (new tab, split pane, scroll, rename, etc.) are reproduced through Windows Terminal's own `settings.json` — no PTY, no TUI, no daemon multiplexing.

## Why a separate tool?

`ccnest` is a full Claude-aware terminal multiplexer. It is great when you want a deeply integrated TUI with sidebars and per-pane Claude context tracking. But sometimes you just want **the Ctrl+T / Ctrl+D / Ctrl+E key feel** without booting a TUI host. `ccnest-launcher` delegates the heavy lifting to Windows Terminal so the launcher itself stays at ~100 lines of Rust with no PTY dependencies.

## Features

- **Single global hotkey** (`Ctrl+Alt+C`) opens Windows Terminal and runs `claude`.
- **Tray icon** with a `Quit` menu — that's the whole UI surface.
- **Drop-in `settings.json` snippet** that re-binds Windows Terminal so all of ccnest's multiplexer keys (Ctrl+T / D / E / W / Q, F2, Alt+arrows, Ctrl+arrows, Shift+PageUp/Down, Shift+arrows) behave the same way as inside ccnest.

## Keybinding parity with ccnest

Multiplexer-style keys are reproduced by Windows Terminal:

| Key | ccnest action | Windows Terminal mapping (this repo) |
|---|---|---|
| `Ctrl+T` | New tab with `claude` | `newTab` + `commandline: "claude"` |
| `Ctrl+D` | Split right with `claude` | `splitPane` (`split: right`) + `claude` |
| `Ctrl+E` | Split down with `claude` | `splitPane` (`split: down`) + `claude` |
| `Ctrl+W` | Close focused pane | `closePane` |
| `Ctrl+Q` | Quit | `closeWindow` |
| `F2` | Rename tab | `openTabRenamer` |
| `Alt+←` / `Alt+→` | Prev / next tab | `prevTab` / `nextTab` |
| `Ctrl+←/→/↑/↓` | Move pane focus | `moveFocus` |
| `Shift+PgUp` / `Shift+PgDn` | Scroll page | `scrollUpPage` / `scrollDownPage` |
| `Shift+↑` / `Shift+↓` | Scroll one line | `scrollUp` / `scrollDown` (`rowsToScroll: 1`) |

ccnest's sidebar / file-tree concept does not exist in Windows Terminal, so those keys are translated to the closest analogue:

| Key | ccnest action | Windows Terminal substitute |
|---|---|---|
| `Ctrl+B` | Toggle sidebar | `commandPalette` (toggle) |
| `Ctrl+F` | Toggle file tree | `sendInput "explorer .\r"` (opens Explorer at the pane's CWD) |
| `Ctrl+1`..`Ctrl+4` | Sidebar section | `switchToTab` 0..3 |

If you would rather leave those four keys unbound, delete those entries from `assets/windows-terminal-keybindings.json` before merging.

## Install

### 1. Build the launcher

Requires Rust (rustup). From the repository root:

```sh
cargo install --path .
```

This drops `ccnest-launcher.exe` into `%USERPROFILE%\.cargo\bin\`, which rustup keeps on `PATH`.

### 2. Auto-start at login (optional)

Press `Win+R`, run `shell:startup`, then drop a shortcut to `%USERPROFILE%\.cargo\bin\ccnest-launcher.exe` into the folder that opens.

### 3. Merge the Windows Terminal keybindings

Open Windows Terminal → **Settings** → **Open JSON file**. In the `actions` array of your `settings.json`, paste the entries from [`assets/windows-terminal-keybindings.json`](assets/windows-terminal-keybindings.json). Existing default bindings for the same keys (e.g. Microsoft's default `Ctrl+T` / `Alt+Shift+D`) are overridden by yours.

Save and reload Windows Terminal.

## Usage

1. After install, launch `ccnest-launcher` (manually, or it auto-starts at login). A small tray icon appears.
2. Press **`Ctrl+Alt+C`** anywhere — Windows Terminal opens with `claude` running in `%USERPROFILE%`.
3. Inside that terminal, use `Ctrl+T` / `Ctrl+D` / `Ctrl+E` etc. as you would inside ccnest. Each new pane / tab is launched with `claude`.
4. Right-click the tray icon → **Quit** to stop the launcher.

## Configuration

The hotkey, command, and CWD are currently hard-coded as `Ctrl+Alt+C`, `claude`, and `%USERPROFILE%`. Edit `src/main.rs` and rebuild to change them — config-file support is on the to-do list.

## Why not just `ccnest --lite`?

`ccnest` would still pull in `ratatui`, `portable-pty`, `vt100`, `git2`, etc., even with the TUI disabled. Keeping `ccnest-launcher` as a separate crate keeps its dependency graph minimal (`global-hotkey`, `tray-icon`, `tao`, `anyhow`) and its release binary small.

## License

MIT.
