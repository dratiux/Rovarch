use super::Choice;
use gtk::glib;
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, glib::Enum, Serialize, Deserialize)]
#[enum_type(name = "RovarchTheme")]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    Rovarch,
    Catppuccin,
    TokyoNight,
    Nord,
    Dracula,
    Gruvbox,
    Everforest,
    RosePine,
    Omarchy,
}

impl Choice for Theme {
    const ALL: &'static [Self] = &[
        Self::Rovarch,
        Self::Catppuccin,
        Self::TokyoNight,
        Self::Nord,
        Self::Dracula,
        Self::Gruvbox,
        Self::Everforest,
        Self::RosePine,
        Self::Omarchy,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Rovarch => "Rovarch",
            Self::Catppuccin => "Catppuccin Mocha",
            Self::TokyoNight => "Tokyo Night",
            Self::Nord => "Nord",
            Self::Dracula => "Dracula",
            Self::Gruvbox => "Gruvbox",
            Self::Everforest => "Everforest",
            Self::RosePine => "Rosé Pine Moon",
            Self::Omarchy => "Omarchy",
        }
    }
}
