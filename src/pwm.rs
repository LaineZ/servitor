use fugit::HertzU32;
use stm32f1xx_hal::gpio::{Alternate, Cr, Dynamic, PA6, Pin};
use stm32f1xx_hal::pac::TIM3;
use stm32f1xx_hal::prelude::*;
use stm32f1xx_hal::rcc::{Clocks, Rcc};
use stm32f1xx_hal::timer::{Ch, Channel, PwmHz, Tim3NoRemap};

pub struct Controller {
    pin: PA6<Dynamic>,
    pwm: Option<PwmHz<TIM3, Tim3NoRemap, Ch<0>, Pin<'A', 6, Alternate>>>,
    tim3: Option<TIM3>,
    pwm_state: PwmState,
    mode: Mode,
}

#[derive(Clone, Copy)]
pub struct PwmState {
    pub frequency: HertzU32,
    pub duty_cycle: u16,
}

impl Default for PwmState {
    fn default() -> Self {
        Self {
            duty_cycle: 0,
            frequency: HertzU32::from_raw(50),
        }
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Mode {
    Disabled,
    Output,
    Input,
}

impl Controller {
    pub fn new(pin: PA6<Dynamic>, tim3: TIM3) -> Self {
        Self {
            tim3: Some(tim3),
            pin,
            pwm_state: PwmState::default(),
            pwm: None,
            mode: Mode::Disabled,
        }
    }

    pub fn configure_output(
        &mut self,
        crl: &mut Cr<'A', false>,
        mapr: &mut stm32f1xx_hal::afio::MAPR,
        rcc: &mut Rcc,
    ) {
        if self.mode != Mode::Output {
            let pin2 = unsafe { core::ptr::read(&self.pin) };
            let tim3 = self.tim3.take().unwrap();
            let pwm = tim3.pwm_hz::<Tim3NoRemap, _, _>(
                pin2.into_alternate_push_pull(crl),
                mapr,
                self.pwm_state.frequency,
                rcc,
            );
    
            self.mode = Mode::Output;
            self.pwm = Some(pwm);   
        }
    }

    pub fn read_pwm(&self, clocks: &Clocks) -> HertzU32 {
        if self.mode == Mode::Input {
            let tim3 = self.tim3.as_ref().unwrap();
            let period = tim3.ccr1().read().bits();
            let _high = tim3.ccr2().read().ccr().bits() as u32;
            let pclk1 = clocks.pclk1().raw();
            let hclk = clocks.hclk().raw();

            let tim3_clk = if hclk == pclk1 { pclk1 } else { pclk1 * 2 };

            return HertzU32::from_raw(tim3_clk.checked_div(period).unwrap_or_default());
        }

        HertzU32::from_raw(0)
    }

    pub fn enable_pwm(&mut self) {
        if let Some(mut pwm) = self.pwm.take() {
            pwm.enable(Channel::C1);
            self.pwm = Some(pwm);
        }
    }

    pub fn disable_pwm(&mut self) {
        if let Some(mut pwm) = self.pwm.take() {
            pwm.disable(Channel::C1);
            self.pwm = Some(pwm);
        }
    }

    pub fn disable(&mut self) {
        match self.mode {
            Mode::Disabled => {}
            Mode::Output => {
                let mut pwm = self.pwm.take().unwrap();
                pwm.disable(Channel::C1);
                self.tim3 = Some(pwm.release().release());
            }
            Mode::Input => {
                let tim = self.tim3.take().unwrap();

                // Stop the counter
                tim.cr1().modify(|_, w| w.cen().clear_bit());

                // Disable capture CH1/CH2
                tim.ccer()
                    .modify(|_, w| w.cc1e().clear_bit().cc2e().clear_bit());

                // Reset slave
                tim.smcr().modify(|_, w| unsafe {
                    w.sms().bits(0);
                    w.ts().bits(0);
                    w
                });

                // Reset capture configuration
                tim.ccmr1_input().modify(|_, w| unsafe {
                    w.cc1s().bits(0);
                    w.cc2s().bits(0);
                    w
                });

                // Clear flags
                tim.sr().modify(|_, w| {
                    w.cc1if().clear_bit();
                    w.cc2if().clear_bit();
                    w
                });

                self.tim3 = Some(tim);
            }
        }

        self.mode = Mode::Disabled;
    }

    pub fn get_max_duty(&self) -> u16 {
        if self.mode == Mode::Output {
            let pwm = self.pwm.as_ref().unwrap();
            return pwm.get_max_duty();
        }

        0
    }

    pub fn set_period(&mut self, frequency: HertzU32) {
        if self.mode == Mode::Output {
            self.pwm_state.frequency = frequency;

            let mut pwm = self.pwm.take();
            pwm.as_mut().unwrap().set_period(self.pwm_state.frequency);
            self.pwm = pwm;
        }
    }

    pub fn set_duty(&mut self, cycle: u16) {
        if self.mode == Mode::Output {
            self.pwm_state.duty_cycle = cycle;

            let mut pwm = self.pwm.take();
            pwm.as_mut()
                .unwrap()
                .set_duty(Channel::C1, self.pwm_state.duty_cycle);
            self.pwm = pwm;
        }
    }
}
