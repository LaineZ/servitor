use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};

use crate::menu::Button;
use crate::{
    menu::{Action, LcdString, Menu},
    state::State,
};

pub struct Settings;

impl Settings {
    pub fn new() -> Self {
        Self {}
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Settings {
    fn len(&self) -> u8 {
        1
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                if state.backlight_on {
                    write!(buf, "Backlight: ON").unwrap();
                } else {
                    write!(buf, "Backlight: OFF").unwrap()
                }
            }

            _ => {}
        }
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button) -> Action {
        if button == Button::Encoder {
            return match pos {
                0 => Action::ToggleBacklight,
                _ => Action::None,
            };
        }

        Action::None
    }
}
