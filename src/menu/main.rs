use core::fmt::Write;

use embedded_hal::{delay::DelayNs, digital::OutputPin};

use crate::menu::info::Info;
use crate::menu::servo_tester::ServoTester;
use crate::menu::{Button, MessageBus};
use crate::{
    menu::{Action, LcdString, Menu, Screen, pwm_generator::PwmGenerator, settings::Settings},
    state::State,
};

#[derive(Debug)]
pub struct Main {}

impl Main {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for Main {
    fn default() -> Self {
        Self::new()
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

    fn button(&mut self, pos: u8, _state: &State, button: Button, message_bus: &mut MessageBus) {
        if button == Button::Encoder {
            match pos {
                0 => {
                    message_bus
                        .push_back(Action::Open(Screen::PwmGenerator(PwmGenerator::new())))
                        .ok();
                }
                1 => {
                    message_bus
                        .push_back(Action::Open(Screen::ServoTester(ServoTester::new())))
                        .ok();
                }
                3 => {
                    message_bus
                        .push_back(Action::Open(Screen::Settings(Settings::new())))
                        .ok();
                }
                _ => {}
            }
        } else {
            message_bus.push_back(Action::Open(Screen::Info(Info))).ok();
        }
    }
}
