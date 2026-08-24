use crate::menu::LcdString;
use core::fmt::Write;
use fugit::HertzU32;


pub const SERVO_FREQUENCIES_HERTZ: [u32; 2] = [50, 100];

pub fn format_freq(buf: &mut LcdString, frequency: HertzU32) {
    let freq_hz = frequency.to_Hz();

    if freq_hz < 10_000 {
        write!(buf, "{}Hz", freq_hz).unwrap();
    } else if freq_hz < 1_000_000 {
        let whole = freq_hz / 1_000;
        let frac = (freq_hz % 1_000) / 10;

        write!(buf, "{}.{:02}kHz", whole, frac).unwrap();
    } else {
        let whole = freq_hz / 1_000_000;
        let frac = (freq_hz % 1_000_000) / 1_000;

        write!(buf, "{}.{:03}MHz", whole, frac).unwrap();
    }
}
