use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use rtt_target::rprintln;

use crate::{
    menu::{Action, LcdString, Menu, Screen, pwm_generator::PwmGenerator, settings::Settings},
    state::State,
};

pub struct Main {}

impl Main {
    pub fn new() -> Self {
        Self {}
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Main {
    fn button(&mut self, pos: u8, _state: &State) -> Action {
        match pos {
            0 => Action::Open(Screen::PwmGenerator(PwmGenerator::new())),
            2 => Action::Open(Screen::Settings(Settings::new())),
            _ => {
                rprintln!("selected: {}", pos);
                Action::None
            }
        }
    }

    fn len(&self) -> u8 {
        3
    }

    fn entry(&self, index: u8, _state: &State, buf: &mut LcdString) {
        match index {
            0 => write!(buf, "PWM generator").unwrap_or_default(),
            1 => write!(buf, "Servo tester").unwrap_or_default(),
            2 => write!(buf, "Settings").unwrap_or_default(),
            _ => {}
        };
    }
}
