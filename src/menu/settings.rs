use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};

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
    fn button(&mut self, pos: u8, _state: &State) -> Action {
        match pos {
            0 => Action::ToggleBacklight,
            _ => Action::None,
        }
    }

    fn len(&self) -> u8 {
        2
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

            1 => {
                let whole = state.battery_mv / 1000;
                let frac = (state.battery_mv % 1000) / 10;
                write!(buf, "VBat: {}.{:02}V", whole, frac).unwrap()
            }

            _ => {}
        }
    }
}
