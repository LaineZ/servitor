pub mod main;
pub mod settings;


use ag_lcd::LcdDisplay;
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

    fn is_main(&self) -> bool {
        match self {
            Screen::Main(x) => true,
            _ => false
        }
    }
}

pub trait Menu<T: OutputPin + Sized, D: DelayNs + Sized> {
    fn entries(&self) -> &[LcdString];
    fn encoder(&mut self, delta: i8) {}
    fn button(&mut self, pos: u8, state: &State) -> Action;
    fn update(&mut self, state: &State) -> bool {
        false
    }
    fn clear_dirty(&mut self) {}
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
        let len = self.current_menu.get_mut::<T, D>().entries().len() as u8;

        if len <= 2 {
            return;
        }
        
        let can_up = self.scroll > 0;
        let can_down = self.scroll + 2 < len;
    
        match (can_up, can_down) {
            (false, true)  => {
                self.lcd.set_character(1, crate::graphics::ARROW_DOWN);
            },
            (true, false)  => {
                self.lcd.set_character(1, crate::graphics::ARROW_UP);
            },
            (true, true)   => {
                self.lcd.set_character(1, crate::graphics::ARROW_UP_DOWN);
            },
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
        let len = self.current_menu.get_mut::<T, D>().entries().len() as i16;
    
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
            },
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
        if menu.update(state) {
            self.lcd.clear();
            menu.clear_dirty();
        }
        
        let entries = menu.entries();
        for row in 0..2 {
            self.lcd.set_position(0, row);
    
            let index = self.scroll as usize + row as usize;
            if index >= entries.len() {
                self.lcd.print("                ");
                continue;
            }
    
            if row == self.cursor {
                self.lcd.print(">");
            } else {
                self.lcd.print(" ");
            }

            self.lcd.set_position(1, row);
            self.lcd.print(entries[index].as_str());
        }
        self.draw_scroll_icon();
    }
}
