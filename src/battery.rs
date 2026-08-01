pub struct Battery {
    millivolts: u16,
    millivolts_filtered: i32,
}

const SMOOTHING: i32 = 128;

impl Battery {
    pub fn new() -> Self {
        Self {
            millivolts: 8400,
            millivolts_filtered: 8400,
        }
    }

    pub fn update(&mut self, adc_value: u16) {
        self.millivolts = (adc_value as u32 * 8400 / 4095) as u16;
        self.millivolts_filtered += (self.millivolts as i32 - self.millivolts_filtered) / SMOOTHING;
    }

    pub fn millivolts(&self) -> u16 {
        self.millivolts
    }

    pub fn millivolts_filtered(&self) -> i32 {
        self.millivolts_filtered
    }
}
