//! Which of the launcher's designs is drawn, and its tokens. [`Design::Overhaul`] is the glass look
//! as it is; each of the others is a whole redesign: its own colours, typefaces, corners and
//! ground here, its own frame and Home in `designs/`. Every page is drawn with the same parts
//! (`glass_ui`), which ask here for their ink, corners and typeface, so Browse, Servers and
//! Settings follow the design too.
//!
//! `HORIZON_LAUNCHER_DESIGN=atlas` opens the launcher in a design; Ctrl+Shift+D (⌘⇧D) turns to the
//! next one in place. The choice isn't saved.
use crate::theme::Theme;
use gpui::Hsla;
use horizon_launcher::backend::Appearance;
use horizon_launcher::themes::Accent;
use horizon_theme::glass::Glass;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Design {
    /// The glass overhaul these start from.
    Overhaul,
    /// The sunset edge to edge, everything to press in one dock at its foot.
    Dock,
    /// Verdigris and copper, everything of an instance on one dense screen.
    Workbench,
    /// A salmon newspaper: the last screenshot leads, release notes are the news.
    Gazette,
    /// An amber terminal, every line with its key.
    Prompt,
    /// A console's shelf of instances, the room lit in the chosen one's colour.
    Shelf,
    /// An inventory window over a hotbar of instances.
    Hotbar,
    /// A travel poster: a cobalt sky, a paper sun and the instance's name.
    Poster,
    /// An airport: a boarding pass for the instance, a split-flap board of worlds and servers.
    Departures,
    /// A diary of worlds, screenshots and updates by day.
    Journal,
    /// A survey map with a pin for each world.
    Atlas,
    /// The Journal's days in the Shelf's light room, as prints on cards.
    Scrapbook,
    /// The Scrapbook at night: its column plain, with Play at the top.
    ScrapbookDark,
    /// The Journal's days in glass over the Dock's sunset.
    Nightfall,
    /// The Journal's days in the Workbench's ruled lines.
    Logbook,
    /// The Journal, the Shelf, the Dock and the Workbench in one: the days along a line.
    Skyline,
}

const ALL: [(Design, &str); 16] = [
    (Design::Overhaul, "overhaul"),
    (Design::Dock, "dock"),
    (Design::Workbench, "workbench"),
    (Design::Gazette, "gazette"),
    (Design::Prompt, "prompt"),
    (Design::Shelf, "shelf"),
    (Design::Hotbar, "hotbar"),
    (Design::Poster, "poster"),
    (Design::Departures, "departures"),
    (Design::Journal, "journal"),
    (Design::Atlas, "atlas"),
    (Design::Scrapbook, "scrapbook"),
    (Design::ScrapbookDark, "scrapbook-dark"),
    (Design::Nightfall, "nightfall"),
    (Design::Logbook, "logbook"),
    (Design::Skyline, "skyline"),
];

/// A design's colours, corners and typefaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub dark: bool,
    pub page: u32,
    /// Panels, and the menus and dialogs above them.
    pub plate: u32,
    pub float: u32,
    pub edge: Option<u32>,
    /// Text, and (at a few opacities) every quiet fill.
    pub ink: u32,
    pub accent: u32,
    /// The accent as text and thin marks, readable on the page and the plates.
    pub accent_text: u32,
    /// The roundest a corner gets; 0 is square.
    pub corner: f32,
    pub font: &'static str,
    pub display: &'static str,
}

/// Play's size, corners and lettering.
#[derive(Clone, Copy)]
pub struct PlayShape {
    pub width: f32,
    pub height: f32,
    pub radius: f32,
    pub size: f32,
    pub font: &'static str,
    /// Instead of the accent and what reads on it.
    pub fill: Option<u32>,
    pub ink: Option<u32>,
}

const GEIST: &str = horizon_theme::FONT;
const MONO: &str = horizon_theme::MONO;
const PIXEL: &str = horizon_theme::PIXEL;
const SERIF: &str = horizon_theme::SERIF;
const BRICOLAGE: &str = horizon_theme::night::FONT;
const BRICOLAGE_DISPLAY: &str = horizon_theme::night::DISPLAY_FONT;

const WORKBENCH: Skin = Skin {
    dark: true,
    page: 0x12201d,
    plate: 0x192b27,
    float: 0x213833,
    edge: Some(0x2c4740),
    ink: 0xe4efe8,
    accent: 0xe08a55,
    accent_text: 0xf0a878,
    corner: 5.,
    font: GEIST,
    display: BRICOLAGE,
};
const GAZETTE: Skin = Skin {
    dark: false,
    page: 0xf6d8c4,
    plate: 0xfae5d6,
    float: 0xfdf0e6,
    edge: Some(0xd9ae96),
    ink: 0x2b1a1d,
    accent: 0x0e5257,
    accent_text: 0x0e5257,
    corner: 0.,
    font: SERIF,
    display: SERIF,
};
const PROMPT: Skin = Skin {
    dark: true,
    page: 0x140d06,
    plate: 0x1c1309,
    float: 0x26190b,
    edge: Some(0x55380f),
    ink: 0xffb84d,
    accent: 0xffb84d,
    accent_text: 0xffd694,
    corner: 0.,
    font: MONO,
    display: MONO,
};
const NIGHT: Skin = Skin {
    dark: true,
    page: 0x101116,
    plate: 0x1c1d24,
    float: 0x282a33,
    edge: None,
    ink: 0xf1f2f6,
    accent: 0x6b46ff,
    accent_text: 0xb3a2ff,
    corner: 22.,
    font: GEIST,
    display: BRICOLAGE,
};
const SHELF: Skin = Skin {
    dark: false,
    page: 0xe9ecf1,
    plate: 0xf8f9fb,
    float: 0xffffff,
    edge: None,
    ink: 0x1f2430,
    accent: 0x3b5bdb,
    accent_text: 0x3b5bdb,
    corner: 22.,
    font: GEIST,
    display: BRICOLAGE,
};
const HOTBAR: Skin = Skin {
    dark: false,
    // The window's grey; `hotbar::ground` draws the wall over it.
    page: 0xc6c6c6,
    plate: 0xc6c6c6,
    float: 0xd4d4d4,
    edge: Some(0x3a3a3a),
    ink: 0x26262b,
    accent: 0x3c7a2a,
    accent_text: 0x2c5c1f,
    corner: 0.,
    // Its digits are hard to tell apart when small: titles only.
    font: MONO,
    display: PIXEL,
};
const POSTER: Skin = Skin {
    dark: false,
    page: 0xf3f4ee,
    plate: 0xffffff,
    float: 0xffffff,
    edge: Some(0x14183a),
    ink: 0x14183a,
    accent: 0x1c3fe0,
    accent_text: 0x1c3fe0,
    corner: 0.,
    font: GEIST,
    display: BRICOLAGE_DISPLAY,
};
const DEPARTURES: Skin = Skin {
    dark: true,
    page: 0x0f1113,
    plate: 0x191c1f,
    float: 0x23272b,
    edge: Some(0x2e3338),
    ink: 0xf4f0e2,
    accent: 0xffcb1f,
    accent_text: 0xffd95a,
    corner: 4.,
    font: GEIST,
    display: GEIST,
};
const JOURNAL: Skin = Skin {
    dark: true,
    page: 0x0d2830,
    plate: 0x14353f,
    float: 0x1b424e,
    edge: None,
    ink: 0xf2e9dc,
    accent: 0xff8c7a,
    accent_text: 0xffab9c,
    corner: 14.,
    font: BRICOLAGE,
    display: BRICOLAGE_DISPLAY,
};
const ATLAS: Skin = Skin {
    dark: false,
    page: 0xb9d6dc,
    plate: 0xf4f1df,
    float: 0xfbf9ec,
    edge: Some(0x5d6b52),
    ink: 0x27352c,
    accent: 0xb23a2e,
    accent_text: 0x9c2f25,
    corner: 2.,
    font: GEIST,
    display: SERIF,
};

thread_local! {
    static CURRENT: Cell<Design> = Cell::new(from_env());
    /// The chosen instance's colour, for the designs that take theirs from it (`tinted`).
    static TINT: Cell<Option<u32>> = const { Cell::new(None) };
}

fn from_env() -> Design {
    let asked = std::env::var("HORIZON_LAUNCHER_DESIGN").unwrap_or_default();
    ALL.iter()
        .find(|(_, name)| *name == asked)
        .map_or(Design::Overhaul, |(design, _)| *design)
}

pub fn current() -> Design {
    CURRENT.get()
}

/// Whether a design other than the overhaul is drawn.
pub fn active() -> bool {
    current() != Design::Overhaul
}

pub fn next() {
    let now = ALL.iter().position(|(d, _)| *d == current()).unwrap_or(0);
    CURRENT.set(ALL[(now + 1) % ALL.len()].0);
}

/// Whether the design has the diary's column beside every page (`designs/diary.rs`) and so no bar
/// of pages: Browse and Servers leave out what the column says.
pub fn diary() -> bool {
    matches!(
        current(),
        Design::Journal
            | Design::Scrapbook
            | Design::ScrapbookDark
            | Design::Nightfall
            | Design::Logbook
            | Design::Skyline
    )
}

/// Whether the design takes a colour from the chosen instance.
pub fn tinted() -> bool {
    matches!(
        current(),
        Design::Shelf | Design::Scrapbook | Design::ScrapbookDark | Design::Skyline
    )
}

/// The chosen instance's colour; whether it changed.
pub fn set_tint(colour: Option<u32>) -> bool {
    TINT.replace(colour) != colour
}

/// The design's tokens; none for the overhaul and those over the sunset, which keep the player's
/// theme.
pub fn skin() -> Option<Skin> {
    Some(match current() {
        Design::Overhaul | Design::Dock | Design::Nightfall | Design::Skyline => return None,
        Design::Workbench | Design::Logbook => WORKBENCH,
        Design::Gazette => GAZETTE,
        Design::Prompt => PROMPT,
        Design::Shelf | Design::Scrapbook => {
            let Some(tint) = TINT.get() else {
                return Some(SHELF);
            };
            use horizon_theme::{contrast, glass::mix_oklab};
            let accent = crate::theme::readable_on_white(tint);
            let page = mix_oklab(tint, SHELF.page, 0.20);
            // As text it is on the tinted page too, darker than white.
            let mut accent_text = accent;
            while contrast(accent_text, page) < 4.5 {
                accent_text = mix_oklab(SHELF.ink, accent_text, 0.1);
            }
            Skin {
                page,
                accent,
                accent_text,
                ..SHELF
            }
        }
        Design::ScrapbookDark => {
            let Some(tint) = TINT.get() else {
                return Some(NIGHT);
            };
            let tinted = |c| horizon_theme::glass::mix_oklab(tint, c, 0.12);
            Skin {
                page: tinted(NIGHT.page),
                plate: tinted(NIGHT.plate),
                float: tinted(NIGHT.float),
                accent: tint,
                accent_text: Glass::new(tint, 0., 0.).accent_soft,
                ..NIGHT
            }
        }
        Design::Hotbar => HOTBAR,
        Design::Poster => POSTER,
        Design::Departures => DEPARTURES,
        Design::Journal => JOURNAL,
        Design::Atlas => ATLAS,
    })
}

/// A corner of `radius` as the design rounds it.
pub fn r(radius: f32) -> f32 {
    skin().map_or(radius, |s| radius.min(s.corner))
}

pub fn font() -> &'static str {
    skin().map_or(horizon_theme::glass::FONT, |s| s.font)
}

pub fn display() -> &'static str {
    skin().map_or(horizon_theme::glass::DISPLAY_FONT, |s| s.display)
}

pub fn heading() -> &'static str {
    skin().map_or(horizon_theme::glass::HEADING_FONT, |s| s.display)
}

pub fn play_shape() -> PlayShape {
    let own = PlayShape {
        width: 340.,
        height: 64.,
        radius: r(horizon_theme::glass::radius::LARGE),
        size: 18.,
        font: font(),
        fill: None,
        ink: None,
    };
    let sized = |width, height, size| PlayShape {
        width,
        height,
        size,
        ..own
    };
    match current() {
        Design::Overhaul => own,
        Design::Dock => PlayShape {
            radius: 18.,
            ..sized(176., 56., 18.)
        },
        Design::Workbench => sized(168., 44., 15.),
        Design::Gazette => sized(260., 54., 22.),
        Design::Prompt => sized(300., 44., 17.),
        Design::Shelf => PlayShape {
            radius: 32.,
            ..sized(236., 64., 20.)
        },
        Design::Hotbar => sized(300., 52., 22.),
        Design::Poster => PlayShape {
            fill: Some(0xffd43b),
            ink: Some(POSTER.ink),
            font: BRICOLAGE_DISPLAY,
            ..sized(260., 72., 32.)
        },
        Design::Departures => sized(178., 52., 17.),
        Design::Journal => PlayShape {
            radius: 27.,
            ..sized(168., 54., 18.)
        },
        Design::Atlas => sized(214., 50., 17.),
        Design::Scrapbook | Design::ScrapbookDark => PlayShape {
            radius: 26.,
            ..sized(150., 52., 18.)
        },
        Design::Nightfall => PlayShape {
            radius: 18.,
            ..sized(176., 56., 18.)
        },
        Design::Logbook => sized(160., 40., 15.),
        Design::Skyline => PlayShape {
            radius: 18.,
            ..sized(160., 52., 18.)
        },
    }
}

/// `theme` in the design's colours; as it is when the design keeps the player's.
pub fn dress(theme: Theme) -> Theme {
    let Some(s) = skin() else {
        return match TINT.get().filter(|_| current() == Design::Skyline) {
            Some(tint) => accented(theme, tint),
            None => theme,
        };
    };
    let ink = |a: f32| -> Hsla { crate::glass_ui::color(s.ink).opacity(a) };
    let c = crate::glass_ui::color;
    let appearance = match s.dark {
        true => (Appearance::Dark, gpui::WindowAppearance::Dark),
        false => (Appearance::Light, gpui::WindowAppearance::Light),
    };
    let mut t = Theme::for_appearance(appearance.0, Accent::from_rgb(s.accent), appearance.1);
    t.dark = s.dark;
    t.scene = false;
    t.edge = s.edge;
    t.look = Glass {
        accent_soft: s.accent_text,
        base: s.page,
        plate: s.plate,
        plate_alpha: 1.,
        ..Glass::new(s.accent, theme.look.tint, theme.look.blur)
    };
    use horizon_theme::glass::{fill, ink as at};
    (t.page, t.side, t.surface) = (c(s.page), c(s.page), c(s.float));
    (t.ink, t.ink_soft, t.muted) = (ink(at::FULL), ink(at::SOFT), ink(at::QUIET));
    (t.plate, t.rule, t.button) = (ink(fill::BUTTON), ink(fill::BUTTON), ink(fill::BUTTON));
    (t.plate_soft, t.raised, t.well) =
        (ink(fill::ROW_HOVER), ink(fill::ROW_HOVER), ink(fill::FIELD));
    t.panel = ink(0.04);
    (t.accent, t.face) = (c(s.accent_text), c(s.accent));
    (t.on_accent, t.on_face) = (c(t.look.on_accent), c(t.look.on_accent));
    (t.night.page, t.night.side, t.night.card) = (s.page, s.page, s.plate);
    (t.night.ink, t.night.accent, t.night.accent_hi) = (s.ink, s.accent, s.accent_text);
    t
}

/// The player's theme, with `accent` for its accent.
fn accented(mut t: Theme, accent: u32) -> Theme {
    let c = crate::glass_ui::color;
    t.look = Glass {
        base: t.look.base,
        plate: t.look.plate,
        plate_alpha: t.look.plate_alpha,
        ..Glass::new(accent, t.look.tint, t.look.blur)
    };
    (t.accent, t.face) = (c(t.look.accent_soft), c(accent));
    (t.on_accent, t.on_face) = (c(t.look.on_accent), c(t.look.on_accent));
    t
}

#[cfg(test)]
mod tests {
    use super::*;
    use horizon_theme::contrast;

    /// Every design's text, its accent as text and Play's label read at WCAG AA on what they
    /// are drawn on.
    #[test]
    fn every_design_reads() {
        let tints = [
            None,
            Some(0x6b46ff),
            Some(0xef4444),
            Some(0x22c55e),
            Some(0x3b82f6),
            Some(0x8b8a99),
        ];
        for ((design, name), tint) in ALL.into_iter().flat_map(|d| tints.map(|t| (d, t))) {
            CURRENT.set(design);
            TINT.set(tint);
            let shape = play_shape();
            if let Some(s) = skin() {
                for ground in [s.page, s.plate, s.float] {
                    for (what, c) in [("ink", s.ink), ("accent", s.accent_text)] {
                        let ratio = contrast(c, ground);
                        assert!(ratio >= 4.5, "{name}: {what} on {ground:06x} {ratio:.2}");
                    }
                }
                let look = Glass::new(s.accent, 0., 0.);
                let (fill, ink) = (
                    shape.fill.unwrap_or(look.accent),
                    shape.ink.unwrap_or(look.on_accent),
                );
                let ratio = contrast(ink, fill);
                assert!(ratio >= 4.5, "{name}: Play {ratio:.2}");
            }
        }
        CURRENT.set(Design::Overhaul);
        TINT.set(None);
    }
}
