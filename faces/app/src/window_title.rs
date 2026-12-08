//! The foreground place named by the native window and task switcher.

use super::{App, AudioProgram, menu};
use numinous_core::Era;
use std::fmt;

/// Compare scene identity on a tick. Only a change needs formatting or a
/// notification to the window system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WindowTitle {
    Place(&'static str),
    Cabinet(menu::MenuRoute),
    Study(&'static str),
    Show(&'static str),
    Vibe(&'static str),
    Listen(&'static str),
    Radio(&'static str),
    Room(&'static str, Era),
}

impl fmt::Display for WindowTitle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Numinous  |  ")?;
        match self {
            Self::Place(name) => f.write_str(name),
            Self::Cabinet(route @ menu::MenuRoute::Home) => f.write_str(route.title()),
            Self::Cabinet(menu::MenuRoute::Pause(kind)) => write!(f, "{} paused", kind.title()),
            Self::Cabinet(route) => write!(f, "Cabinet  |  {}", route.title()),
            Self::Study(room) => write!(f, "Study  |  {room}"),
            Self::Show(room) => write!(f, "The Show  |  {room}"),
            Self::Vibe(station) => write!(f, "Vibe  |  {station}"),
            Self::Listen(preset) => write!(f, "Listen  |  {preset}"),
            Self::Radio(station) => write!(f, "radio: {station}"),
            Self::Room(room, era) => {
                f.write_str(room)?;
                if *era != Era::Modern {
                    write!(f, "  |  {}", era.name())?;
                }
                f.write_str("  (esc: menu)")
            }
        }
    }
}

impl App {
    pub(super) fn title(&self) -> WindowTitle {
        let room = self.rooms[self.current].meta().title;
        if self.study.is_some() {
            WindowTitle::Study(room)
        } else if self.show_help && self.menu.is_open() {
            WindowTitle::Cabinet(self.menu.route())
        } else if self.session_viewer.is_open() {
            WindowTitle::Place("Watch Agent")
        } else if let Some(kind) = self.activity_kind() {
            WindowTitle::Place(kind.title())
        } else if self.console.is_open() {
            WindowTitle::Place("Console")
        } else if self.show_journey {
            WindowTitle::Place("Journey")
        } else if self.overture.is_some() {
            WindowTitle::Place("The Overture")
        } else if let Some(station) = self.vibe_station_name() {
            WindowTitle::Vibe(station)
        } else if let Some(preset) = self.listen_preset_name() {
            WindowTitle::Listen(preset)
        } else if self.the_show {
            WindowTitle::Show(room)
        } else if self.audio_program == AudioProgram::Radio
            && let Some(station) = self.radio.and_then(|i| numinous_core::STATIONS.get(i))
        {
            WindowTitle::Radio(station.name)
        } else {
            WindowTitle::Room(room, self.era)
        }
    }

    pub(super) fn changed_window_title(&mut self) -> Option<WindowTitle> {
        let title = self.title();
        (self.last_window_title.replace(title) != Some(title)).then_some(title)
    }

    pub(super) fn sync_window_title(&mut self) {
        if let Some(title) = self.changed_window_title()
            && let Some(window) = &self.window
        {
            window.set_title(&title.to_string());
        }
    }
}
