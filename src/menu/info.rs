use crate::menu::{Action, Button, LcdString, Menu, Screen};
use crate::state::State;
use core::fmt::Write;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

pub struct Info;

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Info {
    fn len(&self) -> u8 {
        2
    }

    fn interactive(&self) -> bool {
        false
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                let whole = state.battery_mv / 1000;
                let frac = (state.battery_mv % 1000) / 10;
                write!(
                    buf,
                    "Bat: {}.{:02}V {}%",
                    whole,
                    frac,
                    state.battery_percentage()
                )
                .unwrap()
            }
            1 => write!(buf, "Servitor v 1.0").unwrap(),

            _ => {}
        };
    }

    fn button(&mut self, _pos: u8, _state: &State, _button: Button) -> Action {
        Action::None
    }
}
