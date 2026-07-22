//! Blinks an LED
//!
//! This assumes that a LED is connected to pc13 as is the case on the blue pill board.
//!
//! Note: Without additional hardware, PC13 should not be used to drive an LED, see page 5.1.2 of
//! the reference manual for an explanation. This is not an issue on the blue pill.

#![deny(unsafe_code)]
#![no_std]
#![no_main]


use cortex_m_rt::entry;
use rtt_target::{rprintln, rtt_init_print};
use stm32f1xx_hal::{hal_02::blocking::delay, i2c, pac, prelude::*};
use embedded_hal::{i2c::I2c};
use panic_halt as _;

const RS: u8 = 1 << 0;
const RW: u8 = 1 << 1;
const EN: u8 = 1 << 2;
const BL: u8 = 1 << 3;
const LCD_ADDR: u8 = 0x27;


fn expander_write(i2c: &mut impl I2c, value: u8) {
    i2c.write(LCD_ADDR, &[value]).unwrap();
}

fn pulse_enable(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, value: u8) {
    expander_write(i2c, value | EN);
    delay.delay_us(1);

    expander_write(i2c, value & !EN);
    delay.delay_us(50);
}

fn write4(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, nibble: u8, rs: bool) {
    let mut value = BL;

    if rs {
        value |= RS;
    }

    value |= (nibble & 0x0F) << 4;

    expander_write(i2c, value);
    pulse_enable(i2c, delay, value);
}

fn write8(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, byte: u8, rs: bool) {
    write4(i2c, delay, byte >> 4, rs);
    write4(i2c, delay, byte & 0x0F, rs);
}

fn command(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, cmd: u8) {
    write8(i2c, delay, cmd, false);
}

fn data(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, value: u8) {
    write8(i2c, delay, value, true);
}

fn print(i2c: &mut impl I2c, delay: &mut impl embedded_hal::delay::DelayNs, s: &str) {
    for b in s.bytes() {
        data(i2c, delay, b);
    }
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    // Get access to the core peripherals from the cortex-m crate
    let cp = cortex_m::Peripherals::take().unwrap();
    // Get access to the device specific peripherals from the peripheral access crate
    let dp = pac::Peripherals::take().unwrap();
    let mut rcc = dp.RCC.constrain();
    let mut afio = dp.AFIO.constrain(&mut rcc);
    let gpiob = dp.GPIOB.split(&mut rcc);

    let scl = gpiob.pb8;
    let sda = gpiob.pb9;

    let mut i2c = dp.I2C1.remap(&mut afio.mapr).blocking_i2c(
        (scl, sda),
        i2c::Mode::Standard {
            frequency: 300.kHz(),
        },
        &mut rcc,
        1000,
        10,
        1000,
        1000,
    );

    

    let mut delay = cp.SYST.delay(&rcc.clocks);

    for i in 0x08..0x7F {
        match i2c.write(i, &[0u8]) {
            Ok(_) => {
                rprintln!("found i2c device: {}", i);
            },
            Err(fail) => {
                rprintln!("failed to read i2c address {}: {:?}", i, fail);
            },
        }
    }

    i2c.write(0x27, &[0x00]).unwrap();
    delay.delay_ms(2000_u16);
    
    i2c.write(0x27, &[0xFF]).unwrap();
    delay.delay_ms(1000_u16);
    
    delay.delay_ms(50_u16);
    write4(&mut i2c, &mut delay, 0x03, false);
    delay.delay_ms(5_u16);

    write4(&mut i2c, &mut delay, 0x03, false);
    delay.delay_us(150_u16);
    write4(&mut i2c, &mut delay, 0x03, false);
    delay.delay_us(150_u16);
    write4(&mut i2c, &mut delay, 0x02, false);
    command(&mut i2c, &mut delay, 0x28);
    command(&mut i2c, &mut delay, 0x08);
    command(&mut i2c, &mut delay, 0x01);
    command(&mut i2c, &mut delay, 0x06);
    command(&mut i2c, &mut delay, 0x0C);

    print(&mut i2c, &mut delay, "Hello world!!!");

    i2c.write(0x27, &[0x00]).unwrap();
    
    loop {}
}
