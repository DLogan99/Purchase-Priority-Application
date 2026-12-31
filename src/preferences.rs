//! Local desktop appearance preferences. Stable names are used in snapshots.

use std::str::FromStr;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiStyle {
    #[default]
    Reactor,
    Modern,
    Minimal,
    ArtDecoLobby,
    ArtDecoMedallions,
}

impl UiStyle {
    pub const ALL: [Self; 5] = [
        Self::Reactor,
        Self::Modern,
        Self::Minimal,
        Self::ArtDecoLobby,
        Self::ArtDecoMedallions,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Reactor => "reactor",
            Self::Modern => "modern",
            Self::Minimal => "minimal",
            Self::ArtDecoLobby => "art-deco-lobby",
            Self::ArtDecoMedallions => "art-deco-medallions",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Reactor => "Reactor",
            Self::Modern => "Modern",
            Self::Minimal => "Minimal",
            Self::ArtDecoLobby => "Art Deco: Grand Lobby",
            Self::ArtDecoMedallions => "Art Deco: Medallions",
        }
    }
}

impl FromStr for UiStyle {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|style| style.as_str() == value)
            .ok_or_else(|| "invalid interface style".into())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColorScheme {
    #[default]
    Phosphor,
    Amber,
    Ice,
}

impl ColorScheme {
    pub const ALL: [Self; 3] = [Self::Phosphor, Self::Amber, Self::Ice];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phosphor => "phosphor",
            Self::Amber => "amber",
            Self::Ice => "ice",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Phosphor => "Phosphor green",
            Self::Amber => "Amber",
            Self::Ice => "Ice blue",
        }
    }
}

impl FromStr for ColorScheme {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|scheme| scheme.as_str() == value)
            .ok_or_else(|| "invalid color scheme".into())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Appearance {
    pub style: UiStyle,
    pub scheme: ColorScheme,
}
