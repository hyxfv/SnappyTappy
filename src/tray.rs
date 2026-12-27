use crate::config::KeyLayout;
use std::io::Cursor;
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::Icon;

pub const GITHUB_URL: &str = "https://github.com/";

#[derive(Default, Clone)]
pub struct MenuIds {
    pub toggle: MenuId,
    pub wasd: MenuId,
    pub arrows: MenuId,
    pub github: MenuId,
    pub exit: MenuId,
}

pub struct TrayState {
    pub _tray: tray_icon::TrayIcon,
    pub toggle_item: MenuItem,
    pub wasd_item: MenuItem,
    pub arrows_item: MenuItem,
}

impl TrayState {
    pub fn set_enabled(&self, enabled: bool) {
        let label = if enabled {
            "Disable SnappyTappy"
        } else {
            "Enable SnappyTappy"
        };
        let _ = self.toggle_item.set_text(label);
    }

    pub fn set_layout(&self, layout: KeyLayout) {
        let _ = self.wasd_item.set_text(if layout == KeyLayout::Wasd {
            "WASD  ✓"
        } else {
            "WASD"
        });
        let _ = self.arrows_item.set_text(if layout == KeyLayout::ArrowKeys {
            "Arrow Keys  ✓"
        } else {
            "Arrow Keys"
        });
    }
}

pub fn build_menu(
    enabled: bool,
    layout: KeyLayout,
) -> (Menu, MenuIds, MenuItem, MenuItem, MenuItem) {
    let menu = Menu::new();
    let toggle = MenuItem::new(
        if enabled {
            "Disable SnappyTappy"
        } else {
            "Enable SnappyTappy"
        },
        true,
        None,
    );

    let rebind = Submenu::new("Rebind Keys", true);
    let wasd = MenuItem::new(
        if layout == KeyLayout::Wasd {
            "WASD  ✓"
        } else {
            "WASD"
        },
        true,
        None,
    );
    let arrows = MenuItem::new(
        if layout == KeyLayout::ArrowKeys {
            "Arrow Keys  ✓"
        } else {
            "Arrow Keys"
        },
        true,
        None,
    );
    let _ = rebind.append_items(&[&wasd, &arrows]);

    let github = MenuItem::new("GitHub", true, None);
    let sep = PredefinedMenuItem::separator();
    let exit_item = MenuItem::new("Exit SnappyTappy", true, None);

    let _ = menu.append_items(&[&toggle, &rebind, &github, &sep, &exit_item]);

    let ids = MenuIds {
        toggle: toggle.id().clone(),
        wasd: wasd.id().clone(),
        arrows: arrows.id().clone(),
        github: github.id().clone(),
        exit: exit_item.id().clone(),
    };
    let _ = MenuEvent::set_event_handler(None::<fn(MenuEvent)>);
    (menu, ids, toggle, wasd, arrows)
}

pub fn load_tray_icon() -> anyhow::Result<Icon> {
    let bytes = include_bytes!("../assets/snappytappy.ico");
    let dir = ico::IconDir::read(Cursor::new(bytes))?;
    let entry = dir
        .entries()
        .iter()
        .min_by_key(|e| {
            let w = if e.width() == 0 {
                256
            } else {
                e.width() as u32
            };
            let h = if e.height() == 0 {
                256
            } else {
                e.height() as u32
            };
            w.abs_diff(32) + h.abs_diff(32)
        })
        .ok_or_else(|| anyhow::anyhow!("ICO contains no images"))?;

    let decoded = entry.decode()?;
    let width = decoded.width();
    let height = decoded.height();
    Icon::from_rgba(decoded.rgba_data().to_vec(), width, height).map_err(Into::into)
}
