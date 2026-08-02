use crate::EncoderSpeed;
use crate::menu::{Action, Button, LcdString, Menu, MessageBus};
use crate::state::State;
use core::fmt::Write;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use fugit::HertzU32;

#[derive(Debug)]
pub struct ServoTester {
    angle: u16,
    max_angle: u16,
}

impl ServoTester {
    pub fn new() -> Self {
        Self {
            max_angle: 180,
            angle: 0,
        }
    }

    fn servo_angle(&self, angle: u16, max_duty: u16) -> u16 {
        let pulse_us = 500 + (angle as u32 * 2000 / self.max_angle as u32);
        (pulse_us * max_duty as u32 / 20000) as u16
    }

    fn apply_angle(&mut self, angle: u16, max_duty: u16, message_bus: &mut MessageBus) {
        self.angle = angle.clamp(0, self.max_angle);
        message_bus
            .push_back(Action::SetDutyCycle(self.servo_angle(self.angle, max_duty)))
            .ok();
    }
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for ServoTester {
    fn init(&mut self, _state: &State, message_bus: &mut MessageBus) {
        message_bus.push_back(Action::DisablePWM).ok();
        message_bus
            .push_back(Action::SetFrequencyAndDutyCyclePercent(
                HertzU32::from_raw(50),
                0,
            ))
            .ok();
        message_bus.push_back(Action::EnablePWM).ok();
    }

    fn len(&self) -> u8 {
        3
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf, "A {}", self.angle).unwrap();
                buf.push(0xDF.into()).unwrap();
                write!(buf, "{}", state.pulse_time_us()).unwrap();
            }

            1 => write!(buf, "Zero").unwrap(),
            2 => write!(buf, "Max").unwrap(),
            _ => {}
        }
    }

    fn encoder_edit(
        &mut self,
        delta: i16,
        _speed: EncoderSpeed,
        state: &State,
        message_bus: &mut MessageBus,
    ) {
        self.apply_angle(
            (self.angle as i16 + delta) as u16,
            state.max_duty_cycle,
            message_bus,
        );
    }

    fn button(&mut self, pos: u8, state: &State, button: Button, message_bus: &mut MessageBus) {
        if button == Button::Encoder {
            match pos {
                0 => {
                    message_bus.push_back(Action::ToggleEdit).ok();
                }

                1 => {
                    self.apply_angle(0, state.max_duty_cycle, message_bus);
                }

                2 => {
                    self.apply_angle(self.max_angle, state.max_duty_cycle, message_bus);
                }

                _ => {}
            }
        }
    }
}
