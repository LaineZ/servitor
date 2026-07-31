pub mod main;
pub mod pwm_generator;
pub mod settings;

use ag_lcd::LcdDisplay;
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use fugit::HertzU32;
use rtt_target::rprintln;

use crate::{
    EncoderSpeed, graphics,
    menu::{main::Main, pwm_generator::PwmGenerator},
    state::State,
};

pub type LcdString = heapless::String<14>;

pub enum Screen {
    Main(main::Main),
    Settings(settings::Settings),
    PwmGenerator(pwm_generator::PwmGenerator),
}

pub enum Action {
    None,
    ToggleBacklight,
    EnterEdit,
    SetFrequency(HertzU32),
    SetDutyCycle(u8),
    Open(Screen),
}

pub enum SelectionType {
    None,
    Selected,
    Focused,
}

impl Screen {
    fn get_mut<T: OutputPin + Sized, D: DelayNs + Sized>(&mut self) -> &mut dyn Menu<T, D> {
        match self {
            Screen::Main(x) => x,
            Screen::Settings(x) => x,
            Screen::PwmGenerator(x) => x,
        }
    }

    fn get<T: OutputPin + Sized, D: DelayNs + Sized>(&self) -> &dyn Menu<T, D> {
        match self {
            Screen::Main(x) => x,
            Screen::Settings(x) => x,
            Screen::PwmGenerator(x) => x,
        }
    }

    fn is_main(&self) -> bool {
        match self {
            Screen::Main(_x) => true,
            _ => false,
        }
    }
}

pub trait Menu<T: OutputPin + Sized, D: DelayNs + Sized> {
    fn len(&self) -> u8;
    fn entry(&self, index: u8, state: &State, buf: &mut LcdString);
    fn encoder_edit(&mut self, _delta: i16, _speed: EncoderSpeed, _state: &State) -> Action {
        Action::None
    }
    fn button(&mut self, pos: u8, state: &State) -> Action;
    fn update(&mut self, _state: &State) {}
}

fn print_line<T, D>(lcd: &mut LcdDisplay<T, D>, row: u8, selection: SelectionType, text: &str)
where
    T: OutputPin,
    D: DelayNs,
{
    lcd.set_position(0, row);
    lcd.print(match selection {
        SelectionType::None => " ",
        SelectionType::Selected => ">",
        SelectionType::Focused => "*",
    });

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
    focused: bool,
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
            focused: false,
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

    fn move_cursor(&mut self, delta: i16) {
        let len = self.current_menu.get_mut::<T, D>().len() as i16;
        let mut index = self.scroll as i16 + self.cursor as i16;
        index += delta;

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

    pub fn update_cursor(&mut self, delta: i16, speed: EncoderSpeed, state: &mut State) {
        if !self.focused {
            self.move_cursor(delta);
        } else {
            let menu = self.current_menu.get_mut::<T, D>();
            match menu.encoder_edit(delta, speed, state) {
                Action::SetFrequency(freq) => {
                    state.frequency = freq;
                }

                Action::SetDutyCycle(value) => {
                    state.duty_cycle = value;
                }

                _ => {}
            }
        }
    }

    pub fn press(&mut self, state: &mut State) {
        if !self.focused {
            let menu = self.current_menu.get_mut::<T, D>();
            let action = menu.button(self.cursor + self.scroll, state);
            match action {
                Action::Open(screen) => {
                    self.switch_screen(screen);
                }
                Action::ToggleBacklight => {
                    state.toggle_backlight();
                }
                Action::EnterEdit => {
                    self.focused = true;
                }
                _ => {}
            }
        } else {
            self.focused = false;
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
            self.focused = false;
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

            let selection_type = if row == self.cursor {
                if self.focused {
                    SelectionType::Focused
                } else {
                    SelectionType::Selected
                }
            } else {
                SelectionType::None
            };

            print_line(&mut self.lcd, row, selection_type, &buf);
        }
        self.draw_scroll_icon();

        self.lcd.set_position(15, 1);
        self.lcd.write(1);
        self.lcd.set_character(0, graphics::battery_rows(state.battery_level()));
        self.lcd.set_position(15, 0);
        self.lcd.write(0);
    }
}
