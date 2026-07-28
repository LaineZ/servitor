use fugit::HertzU32;
use stm32f1xx_hal::time::Hz;

pub struct State {
    pub backlight_on: bool,
    pub frequency: HertzU32,
    /// Duty cycle 0..100%
    pub duty_cycle: u8,
}

impl State {
    pub fn new() -> Self {
        Self {
            backlight_on: true,
            frequency: Hz(4000),
            duty_cycle: 0,
        }
    }

    pub fn toggle_backlight(&mut self) {
        self.backlight_on = !self.backlight_on;
    }
}
