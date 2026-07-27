use ag_lcd::LcdDisplay;
use embedded_hal::{delay::DelayNs, digital::OutputPin};

pub struct State {
    pub backlight_on: bool,
}

impl State {
    pub fn new() -> Self {
        Self {
            backlight_on: true,
        }
    }

    pub fn toggle_backlight(&mut self) {
        self.backlight_on = !self.backlight_on;
    }
}