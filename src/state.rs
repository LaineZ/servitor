use fugit::HertzU32;
use stm32f1xx_hal::time::Hz;

pub struct State {
    pub backlight_on: bool,
    pub frequency: HertzU32,
    /// Duty cycle 0..100%
    pub duty_cycle: u8,
    pub battery_mv: u16,
}

impl State {
    pub fn new() -> Self {
        Self {
            backlight_on: true,
            frequency: Hz(50),
            duty_cycle: 0,
            battery_mv: 8400,
        }
    }

    pub fn battery_level(&self) -> u8 {
        let mv = self.battery_mv.clamp(6000, 8400);
        ((mv - 6000) * 7 / (8400 - 6000)) as u8
    }

    pub fn battery_percentage(&self) -> u8 {
        let mv = self.battery_mv.clamp(6000, 8400) as u32;

        (((mv - 6000) * 100) / (8400 - 6000)) as u8
    }


    pub fn toggle_backlight(&mut self) {
        self.backlight_on = !self.backlight_on;
    }
}
