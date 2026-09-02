use core::time::Duration;
use fugit::{HertzU32, RateExtU32};
use rtt_target::rprintln;
use stm32f1xx_hal::time::Hz;

pub struct State {
    pub backlight_on: bool,
    frequency: HertzU32,
    duty_cycle: u16,
    pub max_duty_cycle: u16,
    pub battery_mv: u16,
    pub pwm_enabled: bool,
}

impl State {
    pub fn new() -> Self {
        Self {
            backlight_on: true,
            frequency: Hz(50),
            duty_cycle: 0,
            pwm_enabled: false,
            max_duty_cycle: 0,
            battery_mv: 8400,
        }
    }

    pub fn duty_cycle(&self) -> u16 {
        self.duty_cycle
    }

    pub fn duty_cycle_percent(&self) -> u8 {
        if self.max_duty_cycle == 0 {
            return 0;
        }

        (((u32::from(self.duty_cycle) * 100 + u32::from(self.max_duty_cycle) / 2)
            / u32::from(self.max_duty_cycle)) as u8)
            .clamp(0, 100)
    }

    pub fn frequency(&self) -> HertzU32 {
        self.frequency
    }

    pub fn set_frequency(&mut self, frequency: HertzU32) {
        self.frequency = frequency.clamp(1.Hz(), 1.MHz());
    }

    pub fn set_duty_cycle(&mut self, duty_cycle: u16) {
        self.duty_cycle = duty_cycle.clamp(0, self.max_duty_cycle);
    }

    pub fn set_duty_cycle_percent(&mut self, percent: u8) {
        self.duty_cycle =
            (u32::from(self.max_duty_cycle) * u32::from(percent.clamp(0, 100)) / 100) as u16;
    }

    pub fn pulse_time(&self) -> Duration {
        if self.duty_cycle == 0 || self.frequency().to_Hz() == 0 {
            return Duration::ZERO;
        }

        Duration::from_nanos(
            self.duty_cycle as u64 * 1_000_000_000
                / (self.frequency.to_Hz() as u64 * self.max_duty_cycle as u64),
        )
    }

    pub fn set_pulse_time(&mut self, duration: Duration) {
        let duty =
            duration.as_nanos() * self.frequency.to_Hz() as u128 * self.max_duty_cycle as u128
                / 1_000_000_000;


        rprintln!("freq: {} dc: {} max: {}", self.frequency().to_Hz(), self.duty_cycle(), self.max_duty_cycle);
        
        self.duty_cycle = duty.clamp(0, self.max_duty_cycle as u128) as u16;
    }

    pub fn battery_level(&self) -> u8 {
        let mv = self.battery_mv.clamp(6000, 8400);
        ((mv - 6000) * 7 / (8400 - 6000)) as u8
    }

    pub fn battery_percentage(&self) -> u8 {
        let mv = self.battery_mv.clamp(6000, 8400) as u32;

        (((mv - 6000) * 100) / (8400 - 6000)) as u8
    }
}

impl Default for State {
    fn default() -> Self {
        Self::new()
    }
}
