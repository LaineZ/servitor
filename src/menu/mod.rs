mod frequency;
mod info;
pub mod main;
pub mod pwm_generator;
mod servo_signal;
mod servo_sweep;
pub mod settings;

use crate::menu::servo_signal::ServoSignal;
use crate::menu::servo_sweep::ServoSweep;
use crate::{
    EncoderSpeed, graphics,
    menu::{main::Main, pwm_generator::PwmGenerator},
    state::State,
};
use ag_lcd::LcdDisplay;
use core::cmp::PartialEq;
use core::marker::PhantomData;
use core::time::Duration;
use embedded_hal::{delay::DelayNs, digital::OutputPin};
use fugit::HertzU32;

pub type LcdString = heapless::String<15>;
pub type MessageBus = heapless::Deque<Action, 16>;

#[derive(Debug)]
pub enum Action {
    None,
    ToggleBacklight,
    ConfigurePWMOutput,
    ConfigurePWMInput,
    DisablePin,
    DisablePWM,
    EnablePWM,
    ToggleEdit,
    TogglePWM,
    SetFrequency(HertzU32),
    SetDutyCyclePercent(u8),
    SetDutyCycle(u16),
    DelayMs(u32),
    SetPulse(Duration),
    Open(Screen),
}

#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Button {
    Encoder,
    Function,
}

#[derive(Copy, Clone, PartialEq)]
pub enum SelectionType {
    NotInteractive,
    None,
    Selected,
    Focused,
}

macro_rules! screens {
    ($($name:ident($ty:ty)),* $(,)?) => {
        #[derive(Debug)]
        pub enum Screen {
            $(
                $name($ty),
            )*
        }

        impl Screen {
            fn get_mut<T: OutputPin, D: DelayNs>(&mut self) -> &mut dyn Menu<T, D> {
                match self {
                    $(Screen::$name(x) => x,)*
                }
            }

            fn is_main(&self) -> bool {
                matches!(self, Screen::Main(_))
            }
        }
    };
}

screens! {
    Main(Main),
    Settings(settings::Settings),
    PwmGenerator(PwmGenerator),
    ServoSignal(ServoSignal),
    ServoSweep(ServoSweep),
    Info(info::Info),
    Frequency(frequency::Frequency)
}

#[allow(clippy::len_without_is_empty)]
pub trait Menu<T: OutputPin + Sized, D: DelayNs + Sized> {
    fn init(&mut self, _state: &State, _message_bus: &mut MessageBus) {}
    fn leave(&mut self, _state: &State, message_bus: &mut MessageBus) {
        message_bus.push_back(Action::DisablePin).ok();
    }
    fn len(&self) -> u8;
    fn entry(&self, index: u8, state: &State, buf: &mut LcdString);
    fn interactive(&self) -> bool {
        true
    }
    fn encoder_edit(
        &mut self,
        _delta: i16,
        _speed: EncoderSpeed,
        _state: &State,
        _message_bus: &mut MessageBus,
    ) {
    }
    fn button(&mut self, _pos: u8, _state: &State, _button: Button, _message_bus: &mut MessageBus) {
    }
    fn update(&mut self, _state: &State, _focused: bool, _message_bus: &mut MessageBus) {}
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
    pub messages: MessageBus,
    pub focused: bool,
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
            messages: MessageBus::new(),
            current_menu: Screen::Main(Main::new()),
            _timer: PhantomData,
            _display: PhantomData,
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
                lcd.set_character(1, graphics::ARROW_DOWN);
            }
            (true, false) => {
                lcd.set_character(1, graphics::ARROW_UP);
            }
            (true, true) => {
                lcd.set_character(1, graphics::ARROW_UP_DOWN);
            }
            _ => {}
        }

        lcd.set_position(15, 1);
        lcd.write(1);
    }

    pub fn switch_screen(&mut self, screen: Screen, state: &State, lcd: &mut LcdDisplay<T, D>) {
        self.current_menu.get_mut::<T, D>().leave(state, &mut self.messages);
        lcd.clear();
        self.current_menu = screen;
        self.cursor = 0;
        self.scroll = 0;
        self.current_menu
            .get_mut::<T, D>()
            .init(state, &mut self.messages);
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
    ) {
        if !self.focused {
            self.move_cursor(delta, lcd);
        } else {
            let menu = self.current_menu.get_mut::<T, D>();
            menu.encoder_edit(delta, speed, state, &mut self.messages);
        }
    }

    pub fn press(&mut self, state: &mut State, button: Button, _lcd: &mut LcdDisplay<T, D>) {
        let menu = self.current_menu.get_mut::<T, D>();
        menu.button(self.cursor + self.scroll, state, button, &mut self.messages);
    }

    pub fn back(&mut self, state: &State, lcd: &mut LcdDisplay<T, D>) {
        if !self.current_menu.is_main() {
            self.switch_screen(Screen::Main(Main::new()), state, lcd);
            self.focused = false;
        }
    }

    pub fn update(&mut self, state: &State) {
        let menu = self.current_menu.get_mut::<T, D>();
        menu.update(state, self.focused, &mut self.messages);
    }

    pub fn draw(&mut self, state: &State, lcd: &mut LcdDisplay<T, D>) {
        let menu = self.current_menu.get_mut::<T, D>();
        let len = menu.len();
        let mut buf = LcdString::new();

        for row in 0..2 {
            buf.clear();
            let index = self.scroll + row;
            if index >= len {
                lcd.print("               ");
                continue;
            }

            menu.entry(index, state, &mut buf);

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

impl<T, D> Default for Ui<T, D>
where
    T: OutputPin + Sized,
    D: DelayNs + Sized,
{
    fn default() -> Self {
        Self::new()
    }
}
