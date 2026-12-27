#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod hook;
mod socd;
mod tray;

use anyhow::Result;
use config::{AppConfig, KeyLayout};
use socd::SocdEngine;
use std::process::Command;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use tray::{MenuIds, TrayState};
use tray_icon::menu::MenuEvent;
use tray_icon::TrayIconBuilder;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::window::WindowId;

struct App {
    cfg: Arc<Mutex<AppConfig>>,
    engine: Arc<Mutex<SocdEngine>>,
    enabled: Arc<AtomicBool>,
    tray_state: Option<TrayState>,
    menu_ids: MenuIds,
    _hook_guard: hook::HookThreadGuard,
}

impl App {
    fn new() -> Result<Self> {
        let cfg = AppConfig::load_or_create()?;
        let enabled = Arc::new(AtomicBool::new(cfg.enabled));
        let engine = Arc::new(Mutex::new(SocdEngine::from_config(&cfg)));
        let cfg_arc = Arc::new(Mutex::new(cfg));
        let hook_guard =
            hook::start_hook_thread(Arc::clone(&cfg_arc), Arc::clone(&engine), Arc::clone(&enabled))?;
        Ok(Self {
            cfg: cfg_arc,
            engine,
            enabled,
            tray_state: None,
            menu_ids: MenuIds::default(),
            _hook_guard: hook_guard,
        })
    }

    fn toggle_enabled(&mut self) {
        let next = !self.enabled.load(Ordering::Acquire);
        self.enabled.store(next, Ordering::Release);
        if !next {
            if let Ok(mut engine) = self.engine.lock() {
                engine.release_all_synthetic();
            }
        }
        if let Ok(mut cfg) = self.cfg.lock() {
            cfg.enabled = next;
            let _ = cfg.save();
        }
        if let Some(state) = &self.tray_state {
            state.set_enabled(next);
        }
    }

    fn set_layout(&mut self, layout: KeyLayout) {
        if let Ok(mut engine) = self.engine.lock() {
            engine.release_all_synthetic();
            if let Ok(mut cfg) = self.cfg.lock() {
                cfg.layout = layout;
                *engine = SocdEngine::from_config(&cfg);
                let _ = cfg.save();
            }
        }
        if let Some(state) = &self.tray_state {
            state.set_layout(layout);
        }
    }

    fn exit_app(&mut self, event_loop: &ActiveEventLoop) {
        self.enabled.store(false, Ordering::Release);
        if let Ok(mut engine) = self.engine.lock() {
            engine.release_all_synthetic();
        }
        self.tray_state = None;
        event_loop.exit();
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, _event_loop: &ActiveEventLoop) {
        if self.tray_state.is_some() {
            return;
        }
        let (enabled_init, layout_init) = self
            .cfg
            .lock()
            .map(|c| (c.enabled, c.layout))
            .unwrap_or((true, KeyLayout::Wasd));
        let icon = match tray::load_tray_icon() {
            Ok(icon) => icon,
            Err(_) => return,
        };
        let (menu, ids, toggle_item, wasd_item, arrows_item) =
            tray::build_menu(enabled_init, layout_init);
        self.menu_ids = ids;
        let tray_icon = match TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("SnappyTappy")
            .with_icon(icon)
            .build()
        {
            Ok(t) => t,
            Err(_) => return,
        };
        self.tray_state = Some(TrayState {
            _tray: tray_icon,
            toggle_item,
            wasd_item,
            arrows_item,
        });
    }

    fn window_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _window_id: WindowId,
        _event: WindowEvent,
    ) {
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            if event.id == self.menu_ids.toggle {
                self.toggle_enabled();
            } else if event.id == self.menu_ids.wasd {
                self.set_layout(KeyLayout::Wasd);
            } else if event.id == self.menu_ids.arrows {
                self.set_layout(KeyLayout::ArrowKeys);
            } else if event.id == self.menu_ids.github {
                let _ = Command::new("cmd")
                    .args(["/C", "start", "", tray::GITHUB_URL])
                    .spawn();
            } else if event.id == self.menu_ids.exit {
                self.exit_app(event_loop);
                break;
            }
        }
    }
}

fn main() -> Result<()> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App::new()?;
    event_loop.run_app(&mut app)?;
    Ok(())
}
