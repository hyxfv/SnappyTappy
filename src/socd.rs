use crate::config::{AppConfig, KeyLayout, SocdMode};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MAPVK_VK_TO_VSC, VIRTUAL_KEY,
    VK_A, VK_D, VK_DOWN, VK_LEFT, VK_RIGHT, VK_S, VK_UP, VK_W,
};

const SNAP_MARKER: usize = 0x534E_4150;

#[inline]
fn is_extended_key(vk: VIRTUAL_KEY) -> bool {
    matches!(vk, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN)
}

#[inline]
fn make_key_input(vk: VIRTUAL_KEY, down: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = if scan != 0 { KEYEVENTF_SCANCODE } else { 0 };
    if !down {
        flags |= KEYEVENTF_KEYUP;
    }
    if is_extended_key(vk) {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }

    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: SNAP_MARKER,
            },
        },
    }
}

#[inline]
fn send_inputs_batch(inputs: &[INPUT]) {
    if inputs.is_empty() {
        return;
    }
    unsafe {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

#[derive(Debug, Clone, Copy)]
pub struct KeyPair {
    left: VIRTUAL_KEY,
    right: VIRTUAL_KEY,
    left_held: bool,
    right_held: bool,
    last_pressed: u8,
    active_output: u8,
}

impl KeyPair {
    const fn new(left: VIRTUAL_KEY, right: VIRTUAL_KEY) -> Self {
        Self {
            left,
            right,
            left_held: false,
            right_held: false,
            last_pressed: 1,
            active_output: 2,
        }
    }

    #[inline]
    fn update(&mut self, side: u8, down: bool, mode: SocdMode) {
        if side == 0 {
            self.left_held = down;
        } else {
            self.right_held = down;
        }
        if down {
            self.last_pressed = side;
        }

        let desired = match (self.left_held, self.right_held) {
            (false, false) => 2,
            (true, false) => 0,
            (false, true) => 1,
            (true, true) => {
                if mode == SocdMode::LastInput {
                    self.last_pressed
                } else {
                    2
                }
            }
        };

        if self.active_output != desired {
            let mut batch: [INPUT; 2] = unsafe { std::mem::zeroed() };
            let mut count = 0usize;

            if self.active_output < 2 {
                let prev_vk = if self.active_output == 0 {
                    self.left
                } else {
                    self.right
                };
                batch[count] = make_key_input(prev_vk, false);
                count += 1;
            }
            if desired < 2 {
                let next_vk = if desired == 0 {
                    self.left
                } else {
                    self.right
                };
                batch[count] = make_key_input(next_vk, true);
                count += 1;
            }

            send_inputs_batch(&batch[..count]);
            self.active_output = desired;
        }
    }

    #[inline]
    fn clear(&mut self) {
        self.left_held = false;
        self.right_held = false;
        self.last_pressed = 1;
        if self.active_output < 2 {
            let vk = if self.active_output == 0 {
                self.left
            } else {
                self.right
            };
            let input = make_key_input(vk, false);
            send_inputs_batch(&[input]);
            self.active_output = 2;
        }
    }
}

pub struct SocdEngine {
    mode: SocdMode,
    pairs: [KeyPair; 2],
    lookup: [(u8, u8); 256],
}

impl SocdEngine {
    pub fn from_config(cfg: &AppConfig) -> Self {
        let keys = match cfg.layout {
            KeyLayout::Wasd => [(VK_A, VK_D), (VK_W, VK_S)],
            KeyLayout::ArrowKeys => [(VK_LEFT, VK_RIGHT), (VK_UP, VK_DOWN)],
        };
        let mut lookup = [(u8::MAX, u8::MAX); 256];
        let pairs = [
            KeyPair::new(keys[0].0, keys[0].1),
            KeyPair::new(keys[1].0, keys[1].1),
        ];
        for (index, (left, right)) in keys.into_iter().enumerate() {
            lookup[left as usize] = (index as u8, 0);
            lookup[right as usize] = (index as u8, 1);
        }
        Self {
            mode: cfg.mode,
            pairs,
            lookup,
        }
    }

    #[inline]
    pub fn handle_key_event(&mut self, vk: u32, down: bool) -> bool {
        if vk >= 256 {
            return false;
        }
        let (pair, side) = self.lookup[vk as usize];
        if pair == u8::MAX {
            return false;
        }
        self.pairs[pair as usize].update(side, down, self.mode);
        true
    }

    pub fn release_all_synthetic(&mut self) {
        for pair in &mut self.pairs {
            pair.clear();
        }
    }
}
