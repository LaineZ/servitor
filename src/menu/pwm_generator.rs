use core::fmt::Write;
#[allow(unused_imports)]
use micromath::F32Ext;

use crate::menu::{Button, MessageBus};
use crate::{
    EncoderSpeed,
    menu::{Action, LcdString, Menu},
    state::State,
};
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use fugit::HertzU32;

fn format_freq(buf: &mut LcdString, frequency: HertzU32) {
    let freq_hz = frequency.to_Hz();

    if freq_hz < 10_000 {
        write!(buf, "{}Hz", freq_hz).unwrap();
    } else if freq_hz < 1_000_000 {
        let whole = freq_hz / 1_000;
        let frac = (freq_hz % 1_000) / 10;

        write!(buf, "{}.{:02}kHz", whole, frac).unwrap();
    } else {
        let whole = freq_hz / 1_000_000;
        let frac = (freq_hz % 1_000_000) / 1_000;

        write!(buf, "{}.{:03}MHz", whole, frac).unwrap();
    }
}

#[derive(PartialEq, Clone, Copy, Debug)]
enum Editing {
    None = 0,
    Frequency = 1,
    DutyCycle = 2,
}

#[derive(Debug)]
pub struct PwmGenerator {
    editing: Editing,
    fine: bool,
    duty_percent: Option<u8>,
}

impl PwmGenerator {
    pub fn new() -> Self {
        Self {
            editing: Editing::Frequency,
            fine: false,
            duty_percent: None,
        }
    }

    fn frequency_step(&self, freq: u32, speed: EncoderSpeed) -> u32 {
        if self.fine {
            1
        } else {
            let digits = ((freq as f32).log10().floor() + 1.0) as u8;

            let base = match digits {
                4_u8..=5_u8 => 100,
                6_u8 => 1000,
                _ => 1,
            };

            let mult = match speed {
                EncoderSpeed::Slow => 1,
                EncoderSpeed::Normal => 10,
                EncoderSpeed::Fast => 50,
                EncoderSpeed::VeryFast => 100,
                EncoderSpeed::BlazinglyFast => 200,
            };

            base * mult
        }
    }
}

impl Default for PwmGenerator {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for PwmGenerator {
    fn init(&mut self, state: &State, _message_bus: &mut MessageBus) {
        self.duty_percent = Some(state.duty_cycle_percent())
    }

    fn leave(&mut self, _state: &State, _message_bus: &mut MessageBus) {}

    fn len(&self) -> u8 {
        3
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf, "F ").unwrap_or_default();
                format_freq(buf, state.frequency());
                if self.fine && self.editing == Editing::Frequency {
                    write!(buf, "(F)").unwrap_or_default();
                }
            }
            1 => {
                write!(buf, "D {}%", self.duty_percent.unwrap_or_default()).unwrap_or_default();

                if state.pwm_enabled {
                    write!(buf, " ON").unwrap_or_default();
                } else {
                    write!(buf, " OFF").unwrap_or_default()
                }

                if self.fine && self.editing == Editing::DutyCycle {
                    write!(buf, "(F)").unwrap_or_default();
                }
            }
            2 => write!(buf, "Presets").unwrap_or_default(),
            _ => {}
        };
    }

    fn encoder_edit(
        &mut self,
        delta: i16,
        speed: EncoderSpeed,
        state: &State,
        message_bus: &mut MessageBus,
    ) {
        match self.editing {
            Editing::Frequency => {
                let step = self.frequency_step(state.frequency().to_Hz(), speed);

                let new_freq = state
                    .frequency()
                    .to_Hz()
                    .saturating_add_signed(delta as i32 * step as i32)
                    .clamp(1, 1_000_000);

                message_bus
                    .push_back(Action::SetFrequencyAndDutyCyclePercent(
                        HertzU32::from_raw(new_freq),
                        self.duty_percent.unwrap_or_default(),
                    ))
                    .ok();
            }
            Editing::DutyCycle => {
                let step = match speed {
                    EncoderSpeed::Fast => 5,
                    EncoderSpeed::VeryFast => 10,
                    EncoderSpeed::BlazinglyFast => 15,
                    _ => 1,
                };

                self.duty_percent = Some(
                    (self.duty_percent.unwrap_or_default() as i16 + delta * step).clamp(0, 100)
                        as u8,
                );

                message_bus
                    .push_back(Action::SetDutyCyclePercent(
                        self.duty_percent.unwrap_or_default(),
                    ))
                    .ok();
            }

            _ => {
                unreachable!()
            }
        }
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button, message_bus: &mut MessageBus) {
        if button == Button::Encoder {
            unsafe {
                self.editing = core::mem::transmute::<u8, Editing>(pos + 1);
            }
            message_bus.push_back(Action::ToggleEdit).ok();
        }

        if button == Button::Function {
            if self.editing != Editing::None {
                self.fine = !self.fine;
            } else {
                message_bus.push_back(Action::TogglePWM).ok();
            }
        }
    }

    fn update(&mut self, _state: &State, focused: bool) {
        if !focused {
            self.editing = Editing::None;
        }
    }
}
