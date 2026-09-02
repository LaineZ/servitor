use crate::menu::pwm_generator::PwmGenerator;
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
enum Editing {
    None = 0,
    Step = 1,
    Delay = 2,
    Frequency = 3,
    StartDuration = 4,
    EndDuration = 5,
}

#[derive(Debug)]
pub struct ServoSweep {
    editing: Editing,
    start_duration: Duration,
    end_duration: Duration,
    step: Duration,
    delay_ms: u32,
    selected_frequency: usize,
    running: bool,
}

impl ServoSweep {
    pub fn new() -> Self {
        Self {
            editing: Editing::None,
            start_duration: Duration::from_micros(500),
            end_duration: Duration::from_micros(2000),
            step: Duration::from_micros(10),
            selected_frequency: 0,
            delay_ms: 50,
            running: false,
        }
    }

    fn stop(&mut self, message_bus: &mut MessageBus) {
        message_bus
            .push_back(Action::SetPulse(self.start_duration))
            .ok();
        message_bus.push_back(Action::DelayMs(1000)).ok();
        message_bus.push_back(Action::DisablePWM).ok();
        message_bus.push_back(Action::ConfigurePWMOutput).ok();
        self.running = false;
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for ServoSweep {

    fn init(&mut self, _state: &State, message_bus: &mut MessageBus) {
        message_bus.push_back(Action::ConfigurePWMOutput).ok();
    }
    
    fn len(&self) -> u8 {
        if !self.running { 5 } else { 2 }
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        if !self.running {
            match index {
                0 => {
                    write!(buf, "Step  ").unwrap_or_default();
                    write!(buf, "{}us", self.step.as_micros()).unwrap_or_default();
                }
                1 => {
                    write!(buf, "Delay ").unwrap_or_default();
                    write!(buf, "{}ms", self.delay_ms).unwrap_or_default();
                }
                2 => {
                    write!(buf, "Freq  ").unwrap_or_default();
                    utils::format_freq(buf, state.frequency());
                }
                3 => {
                    write!(buf, "Start ").unwrap_or_default();
                    write!(buf, "{}us", self.start_duration.as_micros()).unwrap_or_default();
                }
                4 => {
                    write!(buf, "End   ").unwrap_or_default();
                    write!(buf, "{}us", self.end_duration.as_micros()).unwrap_or_default();
                }
                _ => {}
            };
        } else {
            match index {
                0 => write!(buf, "Running...").unwrap_or_default(),
                1 => write!(buf, "{}us", state.pulse_time().as_micros()).unwrap_or_default(),
                _ => {}
            }
        }
    }

    fn button(&mut self, pos: u8, _state: &State, button: Button, message_bus: &mut MessageBus) {
        if self.running {
            self.stop(message_bus);
            return;
        }

        if button == Button::Encoder {
            unsafe {
                self.editing = core::mem::transmute::<u8, Editing>(pos + 1);
            }
            message_bus.push_back(Action::ToggleEdit).ok();
        }

        if button == Button::Function {
            message_bus
                .push_back(Action::SetFrequency(HertzU32::from_raw(
                    SERVO_FREQUENCIES_HERTZ[self.selected_frequency],
                )))
                .ok();
            message_bus
                .push_back(Action::SetPulse(self.start_duration))
                .ok();
            message_bus.push_back(Action::EnablePWM).ok();
            self.running = true;
        }
    }

    fn interactive(&self) -> bool {
        !self.running
    }

    fn encoder_edit(
        &mut self,
        delta: i16,
        speed: EncoderSpeed,
        state: &State,
        message_bus: &mut MessageBus,
    ) {
        let add_duration = match speed {
            EncoderSpeed::Slow | EncoderSpeed::Normal => Duration::from_micros(1),
            EncoderSpeed::Fast => Duration::from_micros(5),
            EncoderSpeed::VeryFast => Duration::from_micros(10),
            EncoderSpeed::BlazinglyFast => Duration::from_micros(20),
        };

        match self.editing {
            Editing::Step => {
                if delta > 0 {
                    self.step = self.step.saturating_add(add_duration);
                } else {
                    self.step = self.step.saturating_sub(add_duration);
                }
            }

            Editing::Delay => {
                if delta > 0 {
                    self.delay_ms = self.delay_ms.saturating_add(1);
                } else {
                    self.delay_ms = self.delay_ms.saturating_sub(1);
                }
            }

            Editing::Frequency => {
                self.selected_frequency = ((self.selected_frequency as i16 + delta) as usize)
                    % SERVO_FREQUENCIES_HERTZ.len();
                message_bus
                    .push_back(Action::SetFrequency(HertzU32::from_raw(
                        SERVO_FREQUENCIES_HERTZ[self.selected_frequency],
                    )))
                    .ok();
            }

            Editing::StartDuration => {
                if delta > 0 {
                    self.start_duration = self.start_duration.saturating_add(add_duration);
                } else {
                    self.start_duration = self.start_duration.saturating_sub(add_duration);
                }
            }

            Editing::EndDuration => {
                if delta > 0 {
                    self.start_duration = self.start_duration.saturating_add(add_duration);
                } else {
                    self.start_duration = self.start_duration.saturating_sub(add_duration);
                }
            }

            _ => {}
        };
    }

    fn update(&mut self, state: &State, _focused: bool, message_bus: &mut MessageBus) {
        let pulse = state.pulse_time();
        if self.running {
            if pulse >= self.end_duration {
                self.stop(message_bus);
            }

            message_bus.push_back(Action::DelayMs(self.delay_ms)).ok();
            message_bus
                .push_back(Action::SetPulse(pulse.saturating_add(self.step)))
                .ok();
        }
    }
}
