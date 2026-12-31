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

impl UiStyle {
    /// The color schemes offered for this style. The first is its default.
    pub const fn schemes(self) -> &'static [ColorScheme] {
        match self {
            Self::Reactor | Self::Modern | Self::Minimal => {
                &[ColorScheme::Phosphor, ColorScheme::Amber, ColorScheme::Ice]
            }
            Self::ArtDecoLobby | Self::ArtDecoMedallions => &[
                ColorScheme::DecoNoir,
                ColorScheme::DecoEmerald,
                ColorScheme::DecoSapphire,
                ColorScheme::DecoBurgundy,
                ColorScheme::DecoIvory,
            ],
        }
    }

    /// Keeps `scheme` if this style offers it, otherwise the style's default.
    pub fn scheme_or_default(self, scheme: ColorScheme) -> ColorScheme {
        if self.schemes().contains(&scheme) {
            scheme
        } else {
            self.schemes()[0]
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
    DecoNoir,
    DecoEmerald,
    DecoSapphire,
    DecoBurgundy,
    DecoIvory,
}

impl ColorScheme {
    pub const ALL: [Self; 8] = [
        Self::Phosphor,
        Self::Amber,
        Self::Ice,
        Self::DecoNoir,
        Self::DecoEmerald,
        Self::DecoSapphire,
        Self::DecoBurgundy,
        Self::DecoIvory,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phosphor => "phosphor",
            Self::Amber => "amber",
            Self::Ice => "ice",
            Self::DecoNoir => "deco-noir",
            Self::DecoEmerald => "deco-emerald",
            Self::DecoSapphire => "deco-sapphire",
            Self::DecoBurgundy => "deco-burgundy",
            Self::DecoIvory => "deco-ivory",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Phosphor => "Phosphor green",
            Self::Amber => "Amber",
            Self::Ice => "Ice blue",
            Self::DecoNoir => "Gilded Noir",
            Self::DecoEmerald => "Emerald",
            Self::DecoSapphire => "Sapphire",
            Self::DecoBurgundy => "Burgundy",
            Self::DecoIvory => "Ivory",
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
