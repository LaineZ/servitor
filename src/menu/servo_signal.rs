use crate::menu::pwm_generator::Editing;
use crate::menu::{Action, Button, LcdString, Menu, MessageBus};
use crate::state::State;
use crate::utils::SERVO_FREQUENCIES_HERTZ;
use crate::{EncoderSpeed, utils};
use core::fmt::Write;
use core::time::Duration;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use fugit::HertzU32;

#[derive(Debug)]
pub struct ServoSignal {
    editing: Editing,
    selected_frequency: usize,
}

impl ServoSignal {
    pub fn new() -> Self {
        Self {
            editing: Editing::None,
            selected_frequency: 0,
        }
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for ServoSignal {
    fn init(&mut self, _state: &State, message_bus: &mut MessageBus) {
        message_bus.push_back(Action::ConfigurePWMOutput).ok();
        message_bus
            .push_back(Action::SetFrequency(HertzU32::from_raw(50)))
            .ok();
    }

    fn len(&self) -> u8 {
        2
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf, "F ").unwrap();
                utils::format_freq(buf, state.frequency());
            }
            1 => {
                write!(buf, "P {}us", state.pulse_time().as_micros()).unwrap();

                if state.pwm_enabled {
                    write!(buf, " ON").unwrap_or_default();
                } else {
                    write!(buf, " OFF").unwrap_or_default()
                }
            }
            _ => {}
        }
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
                self.selected_frequency = ((self.selected_frequency as i16 + delta) as usize)
                    % SERVO_FREQUENCIES_HERTZ.len();

                let freq = SERVO_FREQUENCIES_HERTZ[self.selected_frequency];
                let duty = state.pulse_time();

                message_bus
                    .push_back(Action::SetFrequency(HertzU32::from_raw(freq)))
                    .ok();
                message_bus.push_back(Action::SetPulse(duty)).ok();
            }

            Editing::DutyCycle => {
                let mut pt = state.pulse_time();

                let add_duration = match speed {
                    EncoderSpeed::Slow | EncoderSpeed::Normal => Duration::from_micros(1),
                    EncoderSpeed::Fast => Duration::from_micros(5),
                    EncoderSpeed::VeryFast => Duration::from_micros(10),
                    EncoderSpeed::BlazinglyFast => Duration::from_micros(20),
                };

                if delta > 0 {
                    pt = pt.saturating_add(add_duration);
                } else {
                    pt = pt.saturating_sub(add_duration);
                }

                message_bus.push_back(Action::SetPulse(pt)).ok();
            }

            _ => {}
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
            message_bus.push_back(Action::TogglePWM).ok();
        }
    }

    fn update(&mut self, _state: &State, focused: bool, _message_bus: &mut MessageBus) {
        if !focused {
            self.editing = Editing::None;
        }
    }
}
