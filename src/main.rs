// ccnest-launcher: tray-resident global hotkey launcher for Claude Code.
//
// Pressing the registered hotkey (default `Ctrl+Alt+C`) spawns a fresh
// Windows Terminal window running `claude` in the user's home directory.
// All in-terminal multiplexer-like keybindings (Ctrl+T, Ctrl+D/E, Ctrl+W,
// Alt+Arrow, Ctrl+Arrow, F2, etc.) are delivered by Windows Terminal's own
// `settings.json` — see `assets/windows-terminal-keybindings.json`.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use std::process::Command;

use anyhow::{Context, Result};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem},
    Icon, TrayIconBuilder,
};

const HOTKEY_MODS: Modifiers = Modifiers::from_bits_truncate(
    Modifiers::CONTROL.bits() | Modifiers::ALT.bits(),
);
const HOTKEY_CODE: Code = Code::KeyC;

fn main() -> Result<()> {
    let event_loop = EventLoopBuilder::new().build();

    let hotkey_manager = GlobalHotKeyManager::new()
        .context("failed to create global hotkey manager")?;
    let hotkey = HotKey::new(Some(HOTKEY_MODS), HOTKEY_CODE);
    let hotkey_id = hotkey.id();
    hotkey_manager
        .register(hotkey)
        .context("failed to register Ctrl+Alt+C")?;

    let menu = Menu::new();
    let quit_item = MenuItem::new("Quit", true, None);
    menu.append(&quit_item)
        .context("failed to append Quit menu item")?;
    let quit_id = quit_item.id().clone();

    let _tray = TrayIconBuilder::new()
        .with_tooltip("ccnest-launcher  (Ctrl+Alt+C → claude)")
        .with_menu(Box::new(menu))
        .with_icon(build_icon())
        .build()
        .context("failed to build tray icon")?;

    let hotkey_rx = GlobalHotKeyEvent::receiver();
    let menu_rx = MenuEvent::receiver();

    event_loop.run(move |_event, _target, control_flow| {
        *control_flow = ControlFlow::Wait;

        while let Ok(ev) = hotkey_rx.try_recv() {
            if ev.id == hotkey_id && ev.state == HotKeyState::Pressed {
                if let Err(err) = spawn_claude() {
                    eprintln!("ccnest-launcher: failed to spawn wt: {err:#}");
                }
            }
        }

        while let Ok(ev) = menu_rx.try_recv() {
            if ev.id == quit_id {
                *control_flow = ControlFlow::Exit;
            }
        }
    });
}

fn spawn_claude() -> Result<()> {
    let cwd = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
    Command::new("wt")
        .args(["-d", &cwd, "-p", "Default", "claude"])
        .spawn()
        .context("could not start `wt`. Is Windows Terminal installed and on PATH?")?;
    Ok(())
}

fn build_icon() -> Icon {
    // Solid-color 16x16 placeholder; replace with `assets/icon.ico` later.
    const SIZE: u32 = 16;
    let rgba: Vec<u8> = (0..SIZE * SIZE)
        .flat_map(|_| [0x36u8, 0x9F, 0xF4, 0xFF])
        .collect();
    Icon::from_rgba(rgba, SIZE, SIZE).expect("16x16 RGBA icon should be valid")
}
