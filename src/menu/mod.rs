pub mod main;
pub mod pwm_generator;
pub mod settings;

use ag_lcd::LcdDisplay;
use core::fmt::Write;
use embedded_hal::{delay::DelayNs, digital::OutputPin};

use crate::{menu::main::Main, state::State};

pub type LcdString = heapless::String<14>;

pub enum Screen {
    Main(main::Main),
    Settings(settings::Settings),
}

pub enum Action {
    None,
    ToggleBacklight,
    Open(Screen),
}

impl Screen {
    fn get_mut<T: OutputPin + Sized, D: DelayNs + Sized>(&mut self) -> &mut dyn Menu<T, D> {
        match self {
            Screen::Main(x) => x,
            Screen::Settings(x) => x,
        }
    }

    fn get<T: OutputPin + Sized, D: DelayNs + Sized>(&self) -> &dyn Menu<T, D> {
        match self {
            Screen::Main(x) => x,
            Screen::Settings(x) => x,
        }
    }

    fn is_main(&self) -> bool {
        match self {
            Screen::Main(x) => true,
            _ => false,
        }
    }
}

pub trait Menu<T: OutputPin + Sized, D: DelayNs + Sized> {
    fn len(&self) -> u8;
    fn entry(&self, index: u8, state: &State, buf: &mut LcdString);
    fn encoder(&mut self, delta: i8) {}
    fn button(&mut self, pos: u8, state: &State) -> Action;
    fn update(&mut self, state: &State) {}
}

fn print_line<T, D>(lcd: &mut LcdDisplay<T, D>, row: u8, selected: bool, text: &str)
where
    T: OutputPin,
    D: DelayNs,
{
    lcd.set_position(0, row);
    lcd.print(if selected { ">" } else { " " });

    lcd.set_position(1, row);
    lcd.print(text);

    for _ in text.len()..14 {
        lcd.print(" ");
    }
}

pub struct Ui<T, D>
where
    T: OutputPin + Sized,
    D: DelayNs + Sized,
{
    current_menu: Screen,
    cursor: u8,
    scroll: u8,
    lcd: LcdDisplay<T, D>,
}

impl<T, D> Ui<T, D>
where
    T: OutputPin + Sized,
    D: DelayNs + Sized,
{
    pub fn new(lcd: LcdDisplay<T, D>) -> Self {
        Self {
            lcd,
            cursor: 0,
            scroll: 0,
            current_menu: Screen::Main(main::Main::new()),
        }
    }

    fn draw_scroll_icon(&mut self) {
        let len = self.current_menu.get_mut::<T, D>().len();
        if len <= 2 {
            return;
        }

        let can_up = self.scroll > 0;
        let can_down = self.scroll + 2 < len;

        match (can_up, can_down) {
            (false, true) => {
                self.lcd.set_character(1, crate::graphics::ARROW_DOWN);
            }
            (true, false) => {
                self.lcd.set_character(1, crate::graphics::ARROW_UP);
            }
            (true, true) => {
                self.lcd.set_character(1, crate::graphics::ARROW_UP_DOWN);
            }
            _ => {}
        }

        self.lcd.set_position(15, 1);
        self.lcd.write(1);
    }

    pub fn switch_screen(&mut self, screen: Screen) {
        self.lcd.clear();
        self.current_menu = screen;
        self.cursor = 0;
        self.scroll = 0;
    }

    pub fn move_cursor(&mut self, delta: i8) {
        let len = self.current_menu.get_mut::<T, D>().len() as i16;
        let mut index = self.scroll as i16 + self.cursor as i16;
        index += delta as i16;

        index = index.clamp(0, len - 1);

        if index < self.scroll as i16 {
            self.lcd.clear();
            self.scroll = index as u8;
            self.cursor = 0;
        } else if index >= self.scroll as i16 + 2 {
            self.lcd.clear();
            self.scroll = (index - 1) as u8;
            self.cursor = 1;
        } else {
            self.cursor = (index - self.scroll as i16) as u8;
        }
    }

    pub fn press(&mut self, state: &mut State) {
        let menu = self.current_menu.get_mut::<T, D>();
        let action = menu.button(self.cursor + self.scroll, state);
        match action {
            Action::Open(screen) => {
                self.switch_screen(screen);
            }
            Action::ToggleBacklight => {
                state.toggle_backlight();
            }
            _ => {}
        }

        self.sync(state);
    }

    fn sync(&mut self, state: &State) {
        if state.backlight_on {
            self.lcd.backlight_on();
        } else {
            self.lcd.backlight_off();
        }
    }

    pub fn back(&mut self) {
        if !self.current_menu.is_main() {
            self.switch_screen(Screen::Main(Main::new()));
        }
    }

    pub fn update(&mut self, state: &State) {
        let menu = self.current_menu.get_mut::<T, D>();
        menu.update(state);
        let len = menu.len();
        let mut buf = LcdString::new();

        for row in 0..2 {
             buf.clear();
            let index = self.scroll + row;
            if index >= len {
                self.lcd.print("              ");
                continue;
            }

            menu.entry(index, &state, &mut buf);
            print_line(&mut self.lcd, row, row == self.cursor, &buf);
        }
        self.draw_scroll_icon();
    }
}
