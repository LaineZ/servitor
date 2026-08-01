use core::fmt::Write;
#[allow(unused_imports)]
use micromath::F32Ext;

use embedded_hal::{delay::DelayNs, digital::OutputPin};
use fugit::HertzU32;
use rtt_target::rprintln;

use crate::{
    EncoderSpeed,
    menu::{Action, LcdString, Menu},
    state::State,
};
use crate::menu::Button;

fn format_freq(buf: &mut LcdString, frequency: HertzU32) {
    let freq_hz = frequency.to_Hz();

    if freq_hz < 1_000 {
        write!(buf, "{}Hz", freq_hz).unwrap();
    } else if freq_hz < 1_000_000 {
        let whole = freq_hz / 1_00;
        let frac = freq_hz % 1_00;

        write!(buf, "{}.{:02}kHz", whole, frac).unwrap();
    } else {
        let whole = freq_hz / 1_000_000;
        let frac = (freq_hz % 1_000_000) / 1_000;

        write!(buf, "{}.{:03}MHz", whole, frac).unwrap();
    }
}

fn frequency_step(freq: u32, speed: EncoderSpeed) -> u32 {
    let digits = ((freq as f32).log10().floor() + 1.0) as u8;

    rprintln!("{}", digits);

    let base = match digits {
        4_u8..=5_u8 => 100,
        6_u8 => 1000,
        _ => 1,
    };

    let mult = match speed {
        EncoderSpeed::Slow => 1,
        EncoderSpeed::Normal => 5,
        EncoderSpeed::Fast => 50,
        EncoderSpeed::VeryFast => 250,
        EncoderSpeed::BlazinglyFast => 500,
    };

    base * mult
}

enum Editing {
    Frequency = 0,
    DutyCycle = 1,
}

pub struct PwmGenerator {
    editing: Editing,
}

impl PwmGenerator {
    pub fn new() -> Self {
        Self {
            editing: Editing::Frequency,
        }
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for PwmGenerator {
    fn len(&self) -> u8 {
        3
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf, "F ").unwrap_or_default();
                format_freq(buf, state.frequency);
            }
            1 => {
                if state.duty_cycle > 0 {
                    write!(buf, "D {}%", state.duty_cycle).unwrap_or_default()
                } else {
                    write!(buf, "D OFF").unwrap_or_default()
                }
            }
            2 => write!(buf, "Presets").unwrap_or_default(),
            _ => {}
        };
    }

    fn encoder_edit(&mut self, delta: i16, speed: EncoderSpeed, state: &State) -> Action {
        match self.editing {
            Editing::Frequency => {
                let step = frequency_step(state.frequency.to_Hz(), speed);

                let new_freq = state
                    .frequency
                    .to_Hz()
                    .saturating_add_signed(delta as i32 * step as i32)
                    .clamp(10, 1_000_000);

                Action::SetFrequency(HertzU32::from_raw(new_freq))
            }
            Editing::DutyCycle => {
                Action::SetDutyCycle((state.duty_cycle as i16 + delta).clamp(0, 100) as u8)
            }
        }
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button) -> Action {
        if button == Button::Encoder {
            unsafe {
                self.editing = core::mem::transmute::<u8, Editing>(pos);
            }
            return match pos {
                _ => Action::EnterEdit,
            }
        };

        Action::None
    }
}
