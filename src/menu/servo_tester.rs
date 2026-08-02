use core::fmt::Write;
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::OutputPin;
use fugit::HertzU32;
use crate::EncoderSpeed;
use crate::menu::{Action, Button, LcdString, Menu};
use crate::state::State;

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
}

impl<T: OutputPin + Sized, D: DelayNs + Sized> Menu<T, D> for ServoTester {
    fn len(&self) -> u8 {
        1
    }

    fn entry(&self, index: u8, state: &State, buf: &mut LcdString) {
        match index {
            0 => {
                write!(buf, "Angle: {}°", self.angle).unwrap();
            }

            _ => {}
        }
    }

    fn encoder_edit(&mut self, delta: i16, speed: EncoderSpeed, state: &State) -> Action {
        self.angle = (self.angle as i16 + delta).clamp(0, self.max_angle as i16) as u16;
        Action::SetDutyCycle(self.servo_angle(self.angle, state.max_duty_cycle))
    }

    fn button(&mut self, pos: u8, state: &State, button: Button) -> Action {
        if button == Button::Encoder {
            return Action::ToggleEdit
        }

        Action::None
    }
}