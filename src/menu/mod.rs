pub mod main;
pub mod pwm_generator;
pub mod settings;
mod info;

use core::cmp::PartialEq;
use crate::{
    EncoderSpeed, graphics,
    menu::{main::Main, pwm_generator::PwmGenerator},
    state::State,
};
use ag_lcd::LcdDisplay;
use core::marker::PhantomData;
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use fugit::HertzU32;

pub type LcdString = heapless::String<15>;

pub enum Screen {
    Main(Main),
    Settings(settings::Settings),
    PwmGenerator(PwmGenerator),
    Info(info::Info),
}


pub enum Action {
    None,
    ToggleBacklight,
    EnterEdit,
    SetFrequency(HertzU32),
    SetDutyCycle(u8),
    Open(Screen),
}

#[derive(Copy, Clone, PartialEq)]
pub enum Button {
    Encoder,
    Function
}

#[derive(Copy, Clone, PartialEq)]
pub enum SelectionType {
    NotInteractive,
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
            Screen::Info(x) => x,
        }
    }

    fn get<T: OutputPin + Sized, D: DelayNs + Sized>(&self) -> &dyn Menu<T, D> {
        match self {
            Screen::Main(x) => x,
            Screen::Settings(x) => x,
            Screen::PwmGenerator(x) => x,
            Screen::Info(x) => x,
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
    fn interactive(&self) -> bool {
        true
    }
    fn encoder_edit(&mut self, _delta: i16, _speed: EncoderSpeed, _state: &State) -> Action {
        Action::None
    }
    fn button(&mut self, pos: u8, state: &State, button: Button) -> Action;
    fn update(&mut self, _state: &State) {}
}

fn print_line<T, D>(lcd: &mut LcdDisplay<T, D>, row: u8, selection: SelectionType, text: &str)
where
    T: OutputPin,
    D: DelayNs,
{
    lcd.set_position(0, row);
    lcd.print(match selection {
        SelectionType::NotInteractive => "",
        SelectionType::None => " ",
        SelectionType::Selected => ">",
        SelectionType::Focused => "*",
    });

    if selection == SelectionType::NotInteractive {
        lcd.set_position(0, row);
    } else {
        lcd.set_position(1, row);
    }

    lcd.print(text);

    for _ in text.len()..14 {
        lcd.print(" ");
    }
}

pub struct Ui<T, D> {
    current_menu: Screen,
    focused: bool,
    cursor: u8,
    scroll: u8,
    _timer: PhantomData<T>,
    _display: PhantomData<D>,
}

impl<T, D> Ui<T, D>
where
    T: OutputPin + Sized,
    D: DelayNs + Sized,
{
    pub fn new() -> Self {
        Self {
            focused: false,
            cursor: 0,
            scroll: 0,
            current_menu: Screen::Main(Main::new()),
            _timer: PhantomData::default(),
            _display: PhantomData::default(),
        }
    }

    fn draw_scroll_icon(&mut self, lcd: &mut LcdDisplay<T, D>) {
        let len = self.current_menu.get_mut::<T, D>().len();
        if len <= 2 {
            return;
        }

        let can_up = self.scroll > 0;
        let can_down = self.scroll + 2 < len;

        match (can_up, can_down) {
            (false, true) => {
                lcd.set_character(1, crate::graphics::ARROW_DOWN);
            }
            (true, false) => {
                lcd.set_character(1, crate::graphics::ARROW_UP);
            }
            (true, true) => {
                lcd.set_character(1, crate::graphics::ARROW_UP_DOWN);
            }
            _ => {}
        }

        lcd.set_position(15, 1);
        lcd.write(1);
    }

    pub fn switch_screen(&mut self, screen: Screen, lcd: &mut LcdDisplay<T, D>) {
        lcd.clear();
        self.current_menu = screen;
        self.cursor = 0;
        self.scroll = 0;
    }

    fn move_cursor(&mut self, delta: i16, lcd: &mut LcdDisplay<T, D>) {
        let len = self.current_menu.get_mut::<T, D>().len() as i16;
        let mut index = self.scroll as i16 + self.cursor as i16;
        index += delta;

        index = index.clamp(0, len - 1);

        if index < self.scroll as i16 {
            lcd.clear();
            self.scroll = index as u8;
            self.cursor = 0;
        } else if index >= self.scroll as i16 + 2 {
            lcd.clear();
            self.scroll = (index - 1) as u8;
            self.cursor = 1;
        } else {
            self.cursor = (index - self.scroll as i16) as u8;
        }
    }

    pub fn update_cursor(
        &mut self,
        delta: i16,
        speed: EncoderSpeed,
        state: &mut State,
        lcd: &mut LcdDisplay<T, D>,
    ) -> Action {
        if !self.focused {
            self.move_cursor(delta, lcd);
        } else {
            let menu = self.current_menu.get_mut::<T, D>();
            let govno = menu.encoder_edit(delta, speed, state);

            match govno {
                Action::SetFrequency(freq) => {
                    state.frequency = freq;
                }

                Action::SetDutyCycle(value) => {
                    state.duty_cycle = value;
                }

                _ => {}
            }

            return govno
        }

        Action::None
    }

    pub fn press(&mut self, state: &mut State, button: Button, lcd: &mut LcdDisplay<T, D>) -> Action {
        if !self.focused {
            let menu = self.current_menu.get_mut::<T, D>();
            let action = menu.button(self.cursor + self.scroll, state, button);
            match action {
                Action::Open(screen) => {
                    self.switch_screen(screen, lcd);
                    return Action::None;
                }
                Action::ToggleBacklight => {
                    state.toggle_backlight();
                }
                Action::EnterEdit => {
                    self.focused = true;
                }
                _ => {}
            }
            return action;
        } else {
            self.focused = false;
        }

        Action::None
    }

    pub fn back(&mut self, lcd: &mut LcdDisplay<T, D>) {
        if !self.current_menu.is_main() {
            self.switch_screen(Screen::Main(Main::new()), lcd);
            self.focused = false;
        }
    }

    pub fn update(&mut self, state: &State, lcd: &mut LcdDisplay<T, D>) {
        let menu = self.current_menu.get_mut::<T, D>();
        menu.update(state);
        let len = menu.len();
        let mut buf = LcdString::new();

        for row in 0..2 {
            buf.clear();
            let index = self.scroll + row;
            if index >= len {
                lcd.print("               ");
                continue;
            }

            menu.entry(index, &state, &mut buf);

            if menu.interactive() {
                let selection_type = if row == self.cursor {
                    if self.focused {
                        SelectionType::Focused
                    } else {
                        SelectionType::Selected
                    }
                } else {
                    SelectionType::None
                };

                print_line(lcd, row, selection_type, &buf);
            } else {
                print_line(lcd, row, SelectionType::NotInteractive, &buf);
            }
        }
        self.draw_scroll_icon(lcd);
        lcd.set_character(0, graphics::battery_rows(state.battery_level()));
        lcd.set_position(15, 0);
        lcd.write(0);
    }
}
