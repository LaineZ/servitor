pub const fn battery_rows(level: u8) -> [u8; 8] {
    let mut map = [
        0b01110,
        0b10001,
        0b10001,
        0b10001,
        0b10001,
        0b10001,
        0b10001,
        0b11111,
    ];

    let mut i = 0;
    while i < level && i < 7 {
        map[(6 - i) as usize] = 0b11111;
        i += 1;
    }

    map
}

pub const ARROW_UP: [u8; 8] = [
    0b00100,
    0b01110,
    0b11111,
    0b00000,
    0b00000,
    0b00000,
    0b00000,
    0b00000,
];

pub const ARROW_UP_DOWN: [u8; 8] = [
    0b00100,
    0b01110,
    0b11111,
    0b00000,
    0b00000,
    0b11111,
    0b01110,
    0b00100,
];

pub const ARROW_DOWN: [u8; 8] = [
    0b00000,
    0b00000,
    0b00000,
    0b00000,
    0b00000,
    0b11111,
    0b01110,
    0b00100,
];