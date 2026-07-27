//! Blinks an LED
//!
//! This assumes that a LED is connected to pc13 as is the case on the blue pill board.
//!
//! Note: Without additional hardware, PC13 should not be used to drive an LED, see page 5.1.2 of
//! the reference manual for an explanation. This is not an issue on the blue pill.

#![no_std]
#![no_main]

pub mod graphics;
pub mod menu;
pub mod button;
pub mod state;

use cortex_m_rt::entry;
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::{i2c, pac, prelude::*, timer::FTimerUs};
use ag_lcd::{Cursor, LcdDisplay, Lines};
use panic_rtt_target as _;
use port_expander::dev::pcf8574::Pcf8574;

use crate::{button::Button, graphics::{ARROW_DOWN, battery_rows}, menu::Ui, state::State};


#[entry]
fn main() -> ! {
    rtt_init_print!();
    // Get access to the core peripherals from the cortex-m crate
    let cp = cortex_m::Peripherals::take().unwrap();
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();
    dp.RCC.apb1enr().modify(|_, w| w.tim2en().enabled());
    let mut rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain(&mut rcc);
    let gpiob = dp.GPIOB.split(&mut rcc);
    let mut gpioa = dp.GPIOA.split(&mut rcc);

    let mut encoder_button = Button::new(gpioa.pa2.into_pull_up_input(&mut gpioa.crl));
    let mut back_btn = gpioa.pa3.into_pull_up_input(&mut gpioa.crl);
    let mut button2 = gpioa.pa4.into_pull_up_input(&mut gpioa.crl);

    let pa0 = gpioa.pa0.into_pull_up_input(&mut gpioa.crl);
    let pa1 = gpioa.pa1.into_pull_up_input(&mut gpioa.crl);

    let tim2 = dp.TIM2;

    unsafe {
        tim2.ccmr1_input().modify(|_, w| {
            w.cc1s().ti1();
            w.cc2s().ti2();
            w.ic1f().bits(0b0010);
            w.ic2f().bits(0b0010)
        });   
    }

    tim2.smcr().modify(|_, w| {
        w.sms().encoder_mode_3()
    });

    tim2.cr1().modify(|_, w| w.cen().set_bit());
    
    let scl = gpiob.pb8;
    let sda = gpiob.pb9;

    let mut i2c = dp.I2C1.remap(&mut afio.mapr).blocking_i2c(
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

    

    let mut delay2 = FTimerUs::new(dp.TIM3, &mut rcc).delay();
    let mut delay = cp.SYST.delay(&rcc.clocks);

    let mut i2c_expander = Pcf8574::new(i2c, true, true, true);

    let mut lcd: LcdDisplay<_, _> = LcdDisplay::new_pcf8574(&mut i2c_expander, delay2)
        .with_cursor(Cursor::Off)
        .with_lines(Lines::TwoLines)
        .build();

    lcd.set_character(1, ARROW_DOWN);
    lcd.home();
    let mut ui = Ui::new(lcd);
    let mut state = State::new();

    let mut last = tim2.cnt().read().cnt().bits() as i16 / 4;

    loop {

        let counter = tim2.cnt().read().cnt().bits() as i16;
        let now = counter / 4;
        let delta = last.wrapping_sub(now);
        
        if delta != 0 {
            last = now;
            ui.move_cursor(delta as i8);
        }

        if encoder_button.click() {
            ui.press(&mut state);
        }

        if back_btn.is_low() {
            ui.back();
        }
        
        ui.update(&state);

        // lcd.set_position(15, 1);
        // lcd.write(1); 
        // for i in 0..7 {
        //     lcd.set_character(0, battery_rows(i));
        //     lcd.set_position(15, 0);
        //     delay.delay_ms(200_u16);
        //     lcd.write(0);   
        // }
        
    }
}
