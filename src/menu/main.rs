use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use rtt_target::rprintln;

use crate::{
    menu::{Action, LcdString, Menu, Screen, pwm_generator::PwmGenerator, settings::Settings},
    state::State,
};
use crate::menu::Button;
use crate::menu::info::Info;

pub struct Main {}

impl Main {
    pub fn new() -> Self {
        Self {}
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Main {
    fn len(&self) -> u8 {
        4
    }

    fn entry(&self, index: u8, _state: &State, buf: &mut LcdString) {
        match index {
            0 => write!(buf, "PWM generator").unwrap_or_default(),
            1 => write!(buf, "Servo tester").unwrap_or_default(),
            2 => write!(buf, "Frequency").unwrap_or_default(),
            3 => write!(buf, "Settings").unwrap_or_default(),
            _ => {}
        };
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button) -> Action {
        if button == Button::Encoder {
            return match pos {
                0 => Action::Open(Screen::PwmGenerator(PwmGenerator::new())),
                3 => Action::Open(Screen::Settings(Settings::new())),
                _ => {
                    Action::None
                }
            }
        } else {
            return Action::Open(Screen::Info(Info))
        }

        Action::None
    }
}
