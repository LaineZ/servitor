use fugit::HertzU32;
use rtt_target::rprintln;
use stm32f1xx_hal::gpio::{Alternate, Cr, Dynamic, PA6, Pin};
use stm32f1xx_hal::pac::TIM3;
use stm32f1xx_hal::prelude::*;
use stm32f1xx_hal::rcc::{Clocks, Rcc};
use stm32f1xx_hal::timer::{Ch, Channel, PwmHz, Tim3NoRemap};


const TIMER_FREQUENCY_HZ: u32 = 1_000_000;

pub struct Controller {
    pin: PA6<Dynamic>,
    pwm: Option<PwmHz<TIM3, Tim3NoRemap, Ch<0>, Pin<'A', 6, Alternate>>>,
    tim3: Option<TIM3>,
    pwn_input_state: PwmState,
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

#[derive(Clone, Copy, Eq, PartialEq, Debug)]
pub enum Mode {
    Disabled,
    Output,
    Input,
}

impl Controller {
    pub fn new(pin: PA6<Dynamic>, tim3: TIM3) -> Self {
        Self {
            tim3: Some(tim3),
            pin,
            pwn_input_state: PwmState::default(),
            pwm: None,
            mode: Mode::Disabled,
        }
    }

    pub fn mode(&self) -> Mode {
        self.mode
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
                self.pwn_input_state.frequency,
                rcc,
            );

            self.mode = Mode::Output;
            self.pwm = Some(pwm);
        }
    }

    pub fn configure_input(&mut self, crl: &mut Cr<'A', false>, rcc: &mut Rcc) {
        let pin2 = unsafe { core::ptr::read(&self.pin) };

        pin2.into_floating_input(crl);

        rcc.apb1enr().modify(|_, w| {
            w.tim3en().set_bit()
        });
        
        let tim3 = self.tim3.take().unwrap();

        tim3.cr1().modify(|_, w| w.cen().clear_bit());
        tim3.ccer().write(|w| unsafe { w.bits(0) });
        tim3.dier().write(|w| unsafe { w.bits(0) });
        tim3.sr().write(|w| unsafe { w.bits(0) });
        tim3.ccmr1_input().write(|w| unsafe { w.bits(0) });
        tim3.ccmr2_input().write(|w| unsafe { w.bits(0) });
        tim3.smcr().write(|w| unsafe { w.bits(0) });

        let pclk1 = rcc.clocks.pclk1().raw();
        let hclk = rcc.clocks.hclk().raw();

        let tim3_clk = if hclk == pclk1 { pclk1 } else { pclk1 * 2 };

        let psc = tim3_clk / TIMER_FREQUENCY_HZ - 1;

        tim3.psc().write(|w| unsafe { w.psc().bits(psc as u16) });
        tim3.arr().write(|w| unsafe { w.arr().bits(0xffff) });

        // CH1 = TI1
        // CH2 = TI1 indirect
        tim3.ccmr1_input().modify(|_, w| unsafe {
            w.cc1s().bits(0b01);
            w.cc2s().bits(0b10);
            w
        });

        // CH1 rising
        // CH2 falling
        tim3.ccer().modify(|_, w| {
            w.cc1p().clear_bit();
            w.cc2p().set_bit();
            w
        });

        // Reset timer on rising edge of TI1
        tim3.smcr().modify(|_, w| unsafe {
            w.sms().bits(0b100);
            w.ts().bits(0b101);
            w
        });

        // Enable captures
        tim3.ccer().modify(|_, w| {
            w.cc1e().set_bit();
            w.cc2e().set_bit();
            w
        });

        // Start
        tim3.cr1().modify(|_, w| w.cen().set_bit());

        self.mode = Mode::Input;

        rprintln!(
            "CONFIGURED: CCMR1={:#x} CCER={:#x} SMCR={:#x} CR1={:#x}",
            tim3.ccmr1_input().read().bits(),
            tim3.ccer().read().bits(),
            tim3.smcr().read().bits(),
            tim3.cr1().read().bits(),
        );
        
        self.tim3 = Some(tim3);
    }

    pub fn read_pwm(&self) -> HertzU32 {
        if self.mode != Mode::Input {
            return HertzU32::from_raw(0);
        }

        let tim3 = self.tim3.as_ref().unwrap();
        let ccr1 = tim3.ccr1().read().ccr().bits();
        
        if ccr1 == 0 {
            return HertzU32::from_raw(0);
        }

        HertzU32::from_raw(TIMER_FREQUENCY_HZ / ccr1 as u32)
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
            self.pwn_input_state.frequency = frequency;

            let mut pwm = self.pwm.take();
            pwm.as_mut().unwrap().set_period(self.pwn_input_state.frequency);
            self.pwm = pwm;
        }
    }

    pub fn set_duty(&mut self, cycle: u16) {
        if self.mode == Mode::Output {
            self.pwn_input_state.duty_cycle = cycle;

            let mut pwm = self.pwm.take();
            pwm.as_mut()
                .unwrap()
                .set_duty(Channel::C1, self.pwn_input_state.duty_cycle);
            self.pwm = pwm;
        }
    }
}
