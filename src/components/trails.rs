use iced::{alignment, Element, Length};
use iced::widget::{Column, Row, button, row, space, text};

use crate::constants::icons::{ADD_ICON, DELETE_ICON, HIDE_ICON};
use crate::constants::layout::{BUTTON_GAP, MAXIMUM_SCOPE_HEIGHT, MINIMUM_SCOPE_HEIGHT};
use crate::core::Domain;
use crate::state::{Scope, SignalId, Window};
use crate::theme::MakoTheme;

#[derive(Debug, PartialEq, Clone)]
pub struct State {
    index: usize,
    height: f32,
    entries: Vec<Entry>,
    // TODO: Add iced_autocomplete state and matched signals list here.
}

#[derive(Debug, PartialEq, Clone)]
struct Entry {
    signal: SignalId,
    visible: bool,
    domain: Domain,
    // TODO: Add Vec or HashMap for signal data per window here.
}

#[derive(Debug, Clone)]
pub enum Message {
    // TODO: Add messages for iced_autocomplete events and signal selection here.
    // TODO: Add messages for signal visibility toggling and deletion here.
    // TODO: (later) Add messages for signal reordering here.
}

#[derive(Debug, Clone)]
pub enum Action {

}

impl State {
    pub fn new(index: usize) -> Self {
        Self {
            index,
            height: 150.0,
            entries: Vec::new(),
        }
    }

    pub fn update(&mut self, _message: Message) -> Option<Action> {
        None
    }

    pub fn view<'a, 'b>(&'a self, windows: &[Window]) -> Element<'b, Message, MakoTheme>
    where
        'a: 'b,
    {
        row![
            //scope_handle_bar(self.index),
            Column::new()
                .extend(
                    self.entries
                        .iter()
                        .filter(|e| e.visible)
                        .map(|e| Self::view_trail(e, windows))
                )
                .push(self.view_chooser())
                .push(space::vertical())
                .spacing(BUTTON_GAP)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    fn view_trail<'a, 'b>(_entry: &'a Entry, _windows: &[Window]) -> Element<'b, Message, MakoTheme>
    where
        'a: 'b,
    {
        Row::new()
            // TODO: Add gripper for drag'n'drop reordering of signals.
            .push(text("TODO: Signal name"))
            .push(button(HIDE_ICON))
            .push(button(DELETE_ICON))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center)
            .spacing(BUTTON_GAP)
            .into()
    }

    fn view_chooser<'a, 'b>(&'a self) -> Element<'b, Message, MakoTheme>
    where
        'a: 'b,
    {
        Row::with_capacity(4)
            .push(text(ADD_ICON))
            // TODO: This placeholder text needs to be replaced with a iced_autocomplete widget that allows the user to select a signal from the list of available signals.
            .push(text("TODO: Add signal chooser here"))
            .push(button(ADD_ICON))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center)
            .spacing(BUTTON_GAP)
            .into()
    }
}

impl Scope for State {
    fn height(&self) -> f32 {
        self.height
    }

    fn resize(&mut self, height: f32) {
        self.height = height.clamp(MINIMUM_SCOPE_HEIGHT, MAXIMUM_SCOPE_HEIGHT);
    }

    fn create_plotter(&self) -> crate::state::ScopePlotter {
        todo!("Remove this function from the Scope trait.");
    }

    fn index(&self) -> usize {
        self.index
    }

    fn set_index(&mut self, index: usize) {
        self.index = index;
    }
}
