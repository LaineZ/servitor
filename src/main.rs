//! Blinks an LED
//!
//! This assumes that a LED is connected to pc13 as is the case on the blue pill board.
//!
//! Note: Without additional hardware, PC13 should not be used to drive an LED, see page 5.1.2 of
//! the reference manual for an explanation. This is not an issue on the blue pill.

#![no_std]
#![no_main]

mod battery;
pub mod button;
pub mod graphics;
pub mod menu;
pub mod state;

use crate::battery::Battery;
use crate::menu::Action;
use crate::{button::Button, menu::Ui, state::State};
use ag_lcd::{Cursor, LcdDisplay, Lines};
use core::panic::PanicInfo;
use cortex_m_rt::entry;
use panic_rtt_target as _;
//use panic_halt as _;
use port_expander::dev::pcf8574::Pcf8574;
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::adc::SampleTime;
use stm32f1xx_hal::timer::{Channel, Tim3NoRemap};
use stm32f1xx_hal::{adc, i2c, pac, prelude::*, rcc};

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum EncoderSpeed {
    Slow,
    Normal,
    Fast,
    VeryFast,
    BlazinglyFast,
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    // Get access to the core peripherals from the cortex-m crate

    let mut cp = cortex_m::Peripherals::take().unwrap();

    cp.DCB.enable_trace();
    cp.DWT.enable_cycle_counter();

    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();
    dp.RCC.apb1enr().modify(|_, w| w.tim2en().enabled());
    let mut flash = dp.FLASH.constrain();
    let mut rcc = dp.RCC.freeze(
        rcc::Config::hse(8.MHz())
            .sysclk(72.MHz())
            .pclk1(28.MHz())
            .adcclk(14.MHz()),
        &mut flash.acr,
    );
    let mut afio = dp.AFIO.constrain(&mut rcc);

    let gpiob = dp.GPIOB.split(&mut rcc);
    let mut gpioa = dp.GPIOA.split(&mut rcc);
    let mut adc1 = adc::Adc::new(dp.ADC1, &mut rcc);

    let mut encoder_button = Button::new(gpioa.pa2.into_pull_up_input(&mut gpioa.crl));
    let back_btn = gpioa.pa3.into_pull_up_input(&mut gpioa.crl);
    let mut fn_btn = Button::new(gpioa.pa4.into_pull_up_input(&mut gpioa.crl));

    let _encoder_a = gpioa.pa0.into_pull_up_input(&mut gpioa.crl);
    let _encoder_b = gpioa.pa1.into_pull_up_input(&mut gpioa.crl);
    let mut battery_divider = gpioa.pa5.into_analog(&mut gpioa.crl);
    let pwm_output = gpioa.pa6.into_alternate_push_pull(&mut gpioa.crl);

    let tim2 = dp.TIM2;
    let tim3 = dp.TIM3;
    let tim1 = dp.TIM1;

    unsafe {
        tim2.ccmr1_input().modify(|_, w| {
            w.cc1s().ti1();
            w.cc2s().ti2();
            w.ic1f().bits(0b0010);
            w.ic2f().bits(0b0010)
        });
    }

    tim2.smcr().modify(|_, w| w.sms().encoder_mode_3());
    tim2.cr1().modify(|_, w| w.cen().set_bit());

    let scl = gpiob.pb8;
    let sda = gpiob.pb9;

    let i2c = dp.I2C1.remap(&mut afio.mapr).blocking_i2c(
        (scl, sda),
        i2c::Mode::Standard {
            frequency: 400.kHz(),
        },
        &mut rcc,
        1000,
        10,
        1000,
        1000,
    );

    let delay = cp.SYST.delay(&rcc.clocks);
    let mut delay2 = tim1.delay_us(&mut rcc);
    let mut i2c_expander = Pcf8574::new(i2c, true, true, true);
    let mut battery = Battery::new();
    let mut lcd: LcdDisplay<_, _> = LcdDisplay::new_pcf8574(&mut i2c_expander, delay)
        .with_cursor(Cursor::Off)
        .with_lines(Lines::TwoLines)
        .build();
    lcd.home();
    adc1.set_sample_time(SampleTime::T_239);
    let mut last = tim2.cnt().read().cnt().bits() as i16 / 4;
    let mut state = State::new();

    let mut pwm =
        tim3.pwm_hz::<Tim3NoRemap, _, _>(pwm_output, &mut afio.mapr, state.frequency(), &mut rcc);

    // ебнуть волтаж дивайдер чтобы не пердело
    for _ in 0..1000 {
        battery.update(adc1.read(&mut battery_divider).unwrap_or_default());
    }

    let mut ui = Ui::new();
    loop {
        let counter = tim2.cnt().read().cnt().bits() as i16;
        let now = counter / 4;
        let delta = last.wrapping_sub(now);

        battery.update(adc1.read(&mut battery_divider).unwrap_or_default());

        state.battery_mv = battery.millivolts_filtered() as u16;

        if encoder_button.click() {
            ui.press(&mut state, menu::Button::Encoder, &mut lcd);
        }

        if fn_btn.click() {
            ui.press(&mut state, menu::Button::Function, &mut lcd);
        }

        if delta != 0 {
            // encoder rotation
            last = now;
            let speed = match delta.abs() {
                1 => EncoderSpeed::Slow,
                2 => EncoderSpeed::Normal,
                4 => EncoderSpeed::Fast,
                5 => EncoderSpeed::VeryFast,
                _ => EncoderSpeed::BlazinglyFast,
            };
            ui.update_cursor(delta.clamp(-1, 1), speed, &mut state, &mut lcd)
        }

        if back_btn.is_low() {
            ui.back(&state, &mut lcd);
        }

        ui.draw(&state, &mut lcd);

        loop {
            if let Some(message) = ui.messages.pop_front() {
                rprintln!("{:?}", message);
                match message {
                    Action::Open(screen) => {
                        ui.switch_screen(screen, &state, &mut lcd)
                    }

                    Action::ToggleBacklight => {
                        state.backlight_on = !state.backlight_on;
                        if state.backlight_on {
                            lcd.backlight_on();
                        } else {
                            lcd.backlight_off();
                        }
                    }

                    Action::SetDutyCyclePercent(value) => {
                        state.max_duty_cycle = pwm.get_max_duty();
                        state.set_duty_cycle_percent(value);
                        pwm.set_duty(Channel::C1, state.duty_cycle());
                    }

                    Action::SetFrequencyAndDutyCyclePercent(hertz, percent) => {
                        state.max_duty_cycle = pwm.get_max_duty();
                        state.set_frequency(hertz);
                        state.set_duty_cycle_percent(percent);
                        pwm.set_duty(Channel::C1, state.duty_cycle());
                        pwm.set_period(hertz);
                    }

                    Action::TogglePWM => {
                        state.pwm_enabled = !state.pwm_enabled;
                        if state.pwm_enabled {
                            pwm.enable(Channel::C1);
                        } else {
                            pwm.disable(Channel::C1);
                        }
                    }

                    Action::DisablePWM => {
                        state.pwm_enabled = false;
                        pwm.disable(Channel::C1);
                    }

                    Action::EnablePWM => {
                        state.pwm_enabled = true;
                        pwm.enable(Channel::C1);
                    }

                    Action::ToggleEdit => {
                        ui.focused = !ui.focused;
                    }

                    Action::SetDutyCycle(value) => {
                        state.set_duty_cycle(value);
                        pwm.set_duty(Channel::C1, state.duty_cycle());
                    }
                    _ => {}
                }
            } else {
                break;
            }
        }

        ui.update(&state);
    }
}
