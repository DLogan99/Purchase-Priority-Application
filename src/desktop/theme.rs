use purchase_priority::preferences::{Appearance, ColorScheme, UiStyle};

// The styles share color roles so a scheme can be used with any layout.
struct Palette {
    bg: &'static str,
    panel: &'static str,
    section: &'static str,
    input: &'static str,
    control: &'static str,
    hover: &'static str,
    border: &'static str,
    text: &'static str,
    muted: &'static str,
    heading: &'static str,
    header: &'static str,
    accent: &'static str,
    on_accent: &'static str,
    focus: &'static str,
}

fn palette(scheme: ColorScheme) -> Palette {
    match scheme {
        ColorScheme::Phosphor => Palette {
            bg: "#101710",
            panel: "#182218",
            section: "#1a2819",
            input: "#111b11",
            control: "#1c2a1b",
            hover: "#293d25",
            border: "#688257",
            text: "#c5edac",
            muted: "#a9cd91",
            heading: "#d5f4b8",
            header: "#263721",
            accent: "#e7b65f",
            on_accent: "#17170d",
            focus: "#f3c875",
        },
        ColorScheme::Amber => Palette {
            bg: "#1b140c",
            panel: "#271c10",
            section: "#302314",
            input: "#1e160d",
            control: "#2d2012",
            hover: "#402c16",
            border: "#957143",
            text: "#f3cd88",
            muted: "#d2a763",
            heading: "#ffe1a8",
            header: "#382815",
            accent: "#efab42",
            on_accent: "#211407",
            focus: "#ffd078",
        },
        ColorScheme::Ice => Palette {
            bg: "#0d1720",
            panel: "#14232d",
            section: "#182d39",
            input: "#101d26",
            control: "#192c38",
            hover: "#243e50",
            border: "#4e778b",
            text: "#b7eaff",
            muted: "#8cb8cc",
            heading: "#d7f3ff",
            header: "#203848",
            accent: "#83d7f5",
            on_accent: "#10212b",
            focus: "#a6e7ff",
        },
    }
}

pub fn stylesheet(appearance: Appearance) -> String {
    let p = palette(appearance.scheme);
    let mut css = include_str!("theme.css").to_string();
    css.push_str(match appearance.style {
        UiStyle::Reactor => include_str!("reactor.css"),
        UiStyle::Modern => include_str!("modern.css"),
        UiStyle::Minimal => include_str!("minimal.css"),
        UiStyle::ArtDecoLobby => concat!(include_str!("deco.css"), include_str!("deco-lobby.css")),
        UiStyle::ArtDecoMedallions => {
            concat!(
                include_str!("deco.css"),
                include_str!("deco-medallions.css")
            )
        }
    });
    for (key, value) in [
        ("BG", p.bg),
        ("PANEL", p.panel),
        ("SECTION", p.section),
        ("INPUT", p.input),
        ("CONTROL", p.control),
        ("HOVER", p.hover),
        ("BORDER", p.border),
        ("TEXT", p.text),
        ("MUTED", p.muted),
        ("HEADING", p.heading),
        ("HEADER", p.header),
        ("ACCENT", p.accent),
        ("ON_ACCENT", p.on_accent),
        ("FOCUS", p.focus),
    ] {
        css = css.replace(&format!("@{key}@"), value);
    }
    css
}
