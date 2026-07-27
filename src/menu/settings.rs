use core::str::FromStr;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use heapless::format;
use rtt_target::rprintln;

use crate::{
    menu::{Action, LcdString, Menu, Ui},
    state::State,
};

pub struct Settings {
    entries: [LcdString; 1],
    dirty: bool,
}

impl Settings {
    pub fn new() -> Self {
        rprintln!("new instance");
        Self {
            entries: [LcdString::from_str("Backlight").unwrap_or_default()],
            dirty: true,
        }
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Settings {
    fn entries(&self) -> &[LcdString] {
        &self.entries
    }

    fn button(&mut self, pos: u8, _state: &State) -> Action {
        match pos {
            0 => {
                self.dirty = true;
                Action::ToggleBacklight
            }
            _ => Action::None,
        }
    }

    fn update(&mut self, state: &State) -> bool {
        if state.backlight_on {
            self.entries[0] = LcdString::from_str("Backlight: ON").unwrap();
        } else {
            self.entries[0] = LcdString::from_str("Backlight: OFF").unwrap();
        }
        
        self.dirty
    }

    fn clear_dirty(&mut self) {
        self.dirty = false;
    }
}
