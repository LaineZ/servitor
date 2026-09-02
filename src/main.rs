#![no_std]
#![no_main]

mod battery;
pub mod button;
pub mod graphics;
pub mod menu;
mod pwm;
pub mod state;
mod utils;

#[allow(unused_imports)]
use panic_rtt_target as _;
//use panic_halt as _;

use crate::battery::Battery;
use crate::menu::Action;
use crate::pwm::Controller;
use crate::{button::Button, menu::Ui, state::State};
use ag_lcd::{Cursor, LcdDisplay, Lines};
use cortex_m_rt::entry;
use port_expander::dev::pcf8574::Pcf8574;
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::adc::SampleTime;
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
    let pwm_output = gpioa.pa6.into_dynamic(&mut gpioa.crl);

    let tim1 = dp.TIM1;
    let tim2 = dp.TIM2;
    let tim3 = dp.TIM3;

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

    let mut delay = cp.SYST.delay(&rcc.clocks);
    let delay2 = tim1.delay_us(&mut rcc);
    let mut i2c_expander = Pcf8574::new(i2c, true, true, true);
    let mut battery = Battery::new();

    let mut lcd: LcdDisplay<_, _> = LcdDisplay::new_pcf8574(&mut i2c_expander, delay2)
        .with_cursor(Cursor::Off)
        .with_lines(Lines::TwoLines)
        .build();
    lcd.home();

    adc1.set_sample_time(SampleTime::T_239);

    let mut last = tim2.cnt().read().cnt().bits() as i16 / 4;
    let mut state = State::new();
    let mut pin_controller = Controller::new(pwm_output, tim3);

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

        while let Some(message) = ui.messages.pop_front() {
            match message {
                Action::Open(screen) => ui.switch_screen(screen, &state, &mut lcd),

                Action::ToggleBacklight => {
                    state.backlight_on = !state.backlight_on;
                    if state.backlight_on {
                        lcd.backlight_on();
                    } else {
                        lcd.backlight_off();
                    }
                }

                Action::ConfigurePWMOutput => {
                    pin_controller.configure_output(&mut gpioa.crl, &mut afio.mapr, &mut rcc);
                }

                Action::ConfigurePWMInput => {
                    rprintln!(
                        "APB1ENR before = {:#x}",
                        rcc.apb1enr().read().bits()
                    );
                    pin_controller.configure_input(&mut gpioa.crl, &mut rcc);
                }

                Action::SetDutyCyclePercent(value) => {
                    state.max_duty_cycle = pin_controller.get_max_duty(); 
                    state.set_duty_cycle_percent(value);
                    pin_controller.set_duty(state.duty_cycle());
                }

                Action::SetFrequency(hertz) => {
                    state.max_duty_cycle = pin_controller.get_max_duty();
                    state.set_frequency(hertz);
                    pin_controller.set_period(hertz);
                }

                Action::TogglePWM => {
                    state.pwm_enabled = !state.pwm_enabled;
                    if state.pwm_enabled {
                        pin_controller.enable_pwm();
                    } else {
                        pin_controller.disable();
                    }
                }

                Action::DisablePWM => {
                    state.pwm_enabled = false;
                    pin_controller.disable_pwm();
                }

                Action::EnablePWM => {
                    state.pwm_enabled = true;
                    pin_controller.enable_pwm();
                }
                
                Action::ToggleEdit => {
                    ui.focused = !ui.focused;
                }

                Action::SetDutyCycle(value) => {
                    state.set_duty_cycle(value);
                    pin_controller.set_duty(state.duty_cycle());
                }

                Action::SetPulse(value) => {
                    state.max_duty_cycle = pin_controller.get_max_duty();
                    state.set_pulse_time(value);
                    pin_controller.set_duty(state.duty_cycle());
                }

                Action::DelayMs(value) => delay.delay_ms(value),

                Action::DisablePin => {
                    pin_controller.disable();
                }

                _ => {}
            }
        }

        if pin_controller.mode() == pwm::Mode::Input {
            state.input_frequency = pin_controller.read_pwm();
        }

        ui.update(&state);
    }
}
