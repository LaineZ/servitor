use crate::menu::{Action, LcdString, Menu};
use crate::state::State;
use crate::utils::format_freq;
use core::fmt::Write;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;

#[derive(Debug)]
pub struct Frequency;

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for Frequency {
    fn init(&mut self, _state: &State, message_bus: &mut super::MessageBus) {
        message_bus.push_back(Action::ConfigurePWMInput).ok();
    }
    
    fn len(&self) -> u8 {
        1
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf,"F ").unwrap();
                format_freq(buf, state.input_frequency);
            }

            _ => {}
        };
    }

    fn interactive(&self) -> bool {
        false
    }
}
