use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};

use crate::menu::{Button, MessageBus};
use crate::{
    menu::{Action, LcdString, Menu},
    state::State,
};

#[derive(Debug)]
pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Settings {
    fn len(&self) -> u8 {
        1
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        if index == 0 {
            if state.backlight_on {
                write!(buf, "Backlight: ON").unwrap();
            } else {
                write!(buf, "Backlight: OFF").unwrap()
            }
        }
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button, message_bus: &mut MessageBus) {
        if button == Button::Encoder && pos == 0 {
            message_bus.push_back(Action::ToggleBacklight).ok();
        };
    }
}
