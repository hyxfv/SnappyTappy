use crate::config::AppConfig;
use crate::socd::SocdEngine;
use anyhow::{bail, Result};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc, Arc, Mutex, OnceLock,
};
use std::thread::{self, JoinHandle};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, PeekMessageW, PostThreadMessageW,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, HC_ACTION, KBDLLHOOKSTRUCT,
    LLKHF_INJECTED, MSG, PM_NOREMOVE, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_QUIT,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

struct HookContext {
    engine: Arc<Mutex<SocdEngine>>,
    enabled: Arc<AtomicBool>,
}

static HOOK_CTX: OnceLock<HookContext> = OnceLock::new();

pub struct HookThreadGuard {
    thread_id: u32,
    handle: Option<JoinHandle<()>>,
}

impl Drop for HookThreadGuard {
    fn drop(&mut self) {
        unsafe {
            PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0);
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

unsafe extern "system" fn low_level_keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        if let Some(ctx) = HOOK_CTX.get() {
            let kb = &*(lparam as *const KBDLLHOOKSTRUCT);
            let injected = (kb.flags & LLKHF_INJECTED) != 0 || kb.dwExtraInfo == 0x534E_4150;
            if !injected && ctx.enabled.load(Ordering::Acquire) {
                let msg_type = wparam as u32;
                let down = matches!(msg_type, WM_KEYDOWN | WM_SYSKEYDOWN);
                let up = matches!(msg_type, WM_KEYUP | WM_SYSKEYUP);
                if down || up {
                    if let Ok(mut engine) = ctx.engine.lock() {
                        if engine.handle_key_event(kb.vkCode, down) {
                            return 1;
                        }
                    }
                }
            }
        }
    }
    CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam)
}

pub fn start_hook_thread(
    _cfg: Arc<Mutex<AppConfig>>,
    engine: Arc<Mutex<SocdEngine>>,
    enabled: Arc<AtomicBool>,
) -> Result<HookThreadGuard> {
    HOOK_CTX
        .set(HookContext { engine, enabled })
        .map_err(|_| anyhow::anyhow!("keyboard hook was already initialized"))?;

    let (tx, rx) = mpsc::sync_channel::<std::result::Result<u32, String>>(1);
    let handle = thread::spawn(move || unsafe {
        let thread_id = GetCurrentThreadId();
        let mut msg: MSG = std::mem::zeroed();
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
        let module = GetModuleHandleW(std::ptr::null());
        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(low_level_keyboard_proc), module, 0);
        if hook.is_null() {
            let _ = tx.send(Err("SetWindowsHookExW failed".to_string()));
            return;
        }
        let _ = tx.send(Ok(thread_id));
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    });

    match rx.recv() {
        Ok(Ok(thread_id)) => Ok(HookThreadGuard {
            thread_id,
            handle: Some(handle),
        }),
        Ok(Err(message)) => {
            let _ = handle.join();
            bail!("keyboard hook initialization failed: {message}")
        }
        Err(_) => {
            let _ = handle.join();
            bail!("keyboard hook thread exited during initialization")
        }
    }
}
