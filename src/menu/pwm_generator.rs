use core::fmt::Write;

use core::str::FromStr;

use embedded_hal::{delay::DelayNs, digital::OutputPin};

use crate::{menu::{Action, LcdString, Menu}, state::State};

fn format_freq(hz: u32, buf: &mut LcdString) {
    buf.clear();

    if hz < 1_000 {
        write!(buf, "{} Hz", hz).unwrap();
    } else if hz < 1_000_000 {
        let whole = hz / 1_000;
        let frac = (hz % 1_000) / 10;

        write!(buf, "{}.{:02} kHz", whole, frac).unwrap();
    } else {
        let whole = hz / 1_000_000;
        let frac = (hz % 1_000_000) / 10_000;

        write!(buf, "{}.{:02} MHz", whole, frac).unwrap();
    }
}


pub struct PwmGenerator {
    entries: [LcdString; 2],
}

impl PwmGenerator {
    pub fn new() -> Self {
        Self {
            entries: [LcdString::default(), LcdString::default()],
        }
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for PwmGenerator {
    fn len(&self) -> u8 {
        2
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => write!(buf, "Frequency: "),
            1 => write!(buf, "Servo tester"),
            3 => write!(buf, "Settings"),
            _ => unreachable!()
        };
    }
    fn button(&mut self, pos: u8, _state: &State) -> Action {
        match pos {
            0 => {
                Action::ToggleBacklight
            }
            _ => Action::None,
        }
    }

    fn update(&mut self, state: &State) {
    }
}
