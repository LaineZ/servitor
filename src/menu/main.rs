use core::str::FromStr;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use rtt_target::rprintln;

use crate::{menu::{Action, LcdString, Menu, Screen, Ui, settings::Settings}, state::State};

pub struct Main {
    entries: [LcdString; 3],
}

impl Main {
    pub fn new() -> Self {
        Self {
            entries: [
                LcdString::from_str("PWM generator").unwrap(),
                LcdString::from_str("Servo tester").unwrap(),
                LcdString::from_str("Settings").unwrap(),
            ]
        }
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Main {
    fn entries(&self) -> &[LcdString] {
        &self.entries
    }

    fn button(&mut self, pos: u8, state: &State) -> Action {
        match pos {
            2 => {
                 Action::Open(Screen::Settings(Settings::new())) 
            }
            _ => {
                rprintln!("selected: {}", pos);
                Action::None
            }
        }
    }
}