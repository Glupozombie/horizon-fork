//! The launcher's designs (`design.rs`): each file here is one, with its frame (where the pages,
//! search, Settings and the player are) and its Home. What a press does is the same in all of
//! them, and is here: a design only decides where things are and how they look.
use super::*;
use crate::design::Design;
use crate::glass_ui::{self as ui, white, Tone};
use gpui::{canvas, img, point, Image, ObjectFit, RenderImage};
use home_tabs::HomeTab;
use horizon_launcher::instances::{Icon, Instance, Kind as InstanceKind};
use horizon_launcher::screenshots::Shot;
use horizon_launcher::server_list::Server;
use horizon_launcher::worlds::World;
use horizon_theme::glass::{ink, radius};
use multiplayer_page::Reach;
use std::cell::RefCell;
use std::sync::Arc;

mod atlas;
mod departures;
mod diary;
mod dock;
mod gazette;
mod hotbar;
mod journal;
mod logbook;
mod nightfall;
mod poster;
mod prompt;
mod scrapbook;
mod shelf;
mod skyline;
mod workbench;

const LIGHT: FontWeight = FontWeight::NORMAL;
const MEDIUM: FontWeight = FontWeight::MEDIUM;
const SEMI: FontWeight = FontWeight::SEMIBOLD;
const BOLD: FontWeight = FontWeight::BOLD;

/// What a Home shows, read once for it.
struct Home {
    /// The chosen instance, and all of them that have a Home.
    instance: Option<Instance>,
    instances: Vec<Instance>,
    /// The last played first.
    worlds: Vec<World>,
    servers: Vec<(Server, Option<Arc<Image>>)>,
    /// The newest first.
    shots: Vec<Shot>,
    tabs: Vec<(HomeTab, Option<usize>)>,
    notices: Vec<AnyElement>,
    play: Div,
}

impl Home {
    fn name(&self) -> String {
        self.instance
            .as_ref()
            .map_or_else(|| tr("Horizon").to_string(), |i| i.name.clone())
    }

    /// "212 h in total · last played today".
    fn played(&self) -> String {
        self.instance
            .as_ref()
            .map(instances_page::played_line)
            .unwrap_or_default()
    }
}

/// An instance's colour: the one picked for it, else one of the picker's by its id; violet for
/// Horizon's own.
pub(crate) fn colour_of(i: &Instance) -> u32 {
    if let Some(Icon::Colour(hex)) = &i.icon {
        if let Ok(c) = u32::from_str_radix(hex.trim_start_matches('#'), 16) {
            return c;
        }
    }
    if i.kind == InstanceKind::Default {
        return horizon_theme::glass::ACCENT;
    }
    let hash = i.id.bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    let colours = crate::glass_instance::COLOURS;
    colours[(hash >> 16) as usize % colours.len()]
}

/// What a design draws behind its pages, over its page colour.
pub(crate) fn ground(design: Design) -> AnyElement {
    match design {
        Design::Prompt => prompt::ground().into_any_element(),
        Design::Hotbar => hotbar::ground().into_any_element(),
        Design::Journal => journal::ground().into_any_element(),
        Design::Atlas => atlas::ground().into_any_element(),
        _ => div().into_any_element(),
    }
}

fn accent() -> Hsla {
    ui::color(ui::look().accent)
}

fn accent_text() -> Hsla {
    ui::color(ui::look().accent_soft)
}

/// Text in the design's display face.
fn title(size: f32, line: f32) -> Div {
    div()
        .font_family(design::display())
        .font_weight(BOLD)
        .text_size(px(size))
        .line_height(px((size * line).round()))
        .text_color(white(ink::FULL))
}

fn fill_parent() -> Div {
    div().absolute().top_0().left_0().size_full()
}

/// A 1 px line across.
fn rule(a: f32) -> Div {
    div().flex_none().w_full().h(px(1.)).bg(white(a))
}

/// The panel an open tab's list is in.
fn tab_plate(body: Option<AnyElement>) -> Div {
    crate::glass::plate(design::r(radius::PANEL))
        .flex()
        .flex_col()
        .p(px(16.))
        .min_h(px(320.))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .gap(px(12.))
                .children(body),
        )
}

fn facts(w: &World) -> String {
    format!(
        "{} · {}",
        tr(w.mode),
        glass_home::last_played(w.last_played)
    )
}

fn megabytes(n: u64) -> String {
    match n {
        0..1_000_000 => format!("{} kB", n.div_ceil(1000)),
        1_000_000..1_000_000_000 => format!("{:.0} MB", n as f64 / 1e6),
        _ => format!("{:.1} GB", n as f64 / 1e9),
    }
}

impl Launcher {
    /// Home in the design drawn now: what the instance holds, or the open tab of it.
    pub(crate) fn design_home(
        &mut self,
        tag: &str,
        ready: bool,
        notices: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> Div {
        let instance = self.selected_instance().cloned();
        if let Some(home) = instance.as_ref().map(|i| i.home.clone()) {
            self.load_worlds(home.clone(), cx);
            self.load_servers(home.clone(), cx);
            self.load_screenshots(home);
            self.ping_servers(cx);
        }
        let mut home = Home {
            instance,
            instances: (self.instances.list.iter())
                .filter(|i| {
                    i.java.is_none() && matches!(i.kind, InstanceKind::Default | InstanceKind::Own)
                })
                .cloned()
                .collect(),
            worlds: self.worlds.list.clone(),
            servers: self.multiplayer.list.clone(),
            shots: self.screenshots.list.clone(),
            tabs: (self.home_tab_list(cx).into_iter())
                .filter(|(tab, _)| *tab != HomeTab::Overview)
                .collect(),
            notices,
            // The diary designs have it beside every page, drawn by their frame.
            play: if design::diary() {
                div()
            } else {
                self.play_group(tag, ready, cx)
            },
        };
        let notices = std::mem::take(&mut home.notices);
        let body = if self.home_panel_open {
            self.design_section(home, cx)
        } else {
            match design::current() {
                Design::Overhaul | Design::Dock => dock::home(self, home, cx),
                Design::Workbench => workbench::home(self, home, cx),
                Design::Gazette => gazette::home(self, home, cx),
                Design::Prompt => prompt::home(self, home, cx),
                Design::Shelf => shelf::home(self, home, cx),
                Design::Hotbar => hotbar::home(self, home, cx),
                Design::Poster => poster::home(self, home, cx),
                Design::Departures => departures::home(self, home, cx),
                Design::Journal => journal::home(self, home, cx),
                Design::Atlas => atlas::home(self, home, cx),
                Design::Scrapbook | Design::ScrapbookDark => scrapbook::home(self, home, cx),
                Design::Nightfall => nightfall::home(self, home, cx),
                Design::Logbook => logbook::home(self, home, cx),
                Design::Skyline => skyline::home(self, home, cx),
            }
        };
        div()
            .flex()
            .flex_col()
            .when(!notices.is_empty(), |d| {
                d.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(12.))
                        .px(px(48.))
                        .py(px(16.))
                        .children(notices),
                )
            })
            .child(body.flex_1())
    }

    /// The design's frame around the page.
    pub(crate) fn design_frame(
        &mut self,
        page: AnyElement,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let home = self.shown_page() == Page::Play;
        let framed = match design::current() {
            Design::Overhaul | Design::Dock => dock::frame(self, page, cx),
            Design::Workbench => workbench::frame(self, page, cx),
            Design::Gazette => gazette::frame(self, page, home, cx),
            Design::Prompt => prompt::frame(self, page, cx),
            Design::Shelf => shelf::frame(self, page, cx),
            Design::Hotbar => hotbar::frame(self, page, home, cx),
            Design::Poster => poster::frame(self, page, home, cx),
            Design::Departures => departures::frame(self, page, cx),
            Design::Journal => journal::frame(self, page, cx),
            Design::Atlas => atlas::frame(self, page, home, window, cx),
            Design::Scrapbook | Design::ScrapbookDark => scrapbook::frame(self, page, cx),
            Design::Nightfall => nightfall::frame(self, page, cx),
            Design::Logbook => logbook::frame(self, page, cx),
            Design::Skyline => skyline::frame(self, page, cx),
        };
        framed.relative().size_full()
    }

    /// The page drawn: Settings is a dialog over the one before it.
    fn shown_page(&self) -> Page {
        if self.page == Page::Settings {
            self.behind
        } else {
            self.page
        }
    }

    /// A small window has no room for Browse's details beside a diary design's column: a press
    /// on a project opens its page there.
    pub(crate) fn mods_alone(&self) -> bool {
        design::diary() && self.narrow()
    }

    /// Whether the window is too narrow for a design's whole layout.
    fn narrow(&self) -> bool {
        self.window_width < 1180.
    }

    // What a press does.

    /// The pages, each with its name, its icon and whether it is the one drawn.
    fn pages(&self) -> Vec<(Page, &'static str, &'static str, bool)> {
        let shown = self.shown_page();
        Page::in_top_bar(self.wardrobe_shown())
            .map(|(page, name, _)| {
                let icon = match page {
                    Page::Play => "game-controller-01",
                    Page::Mods => "package-01",
                    Page::Servers => "globe-02",
                    _ => "user",
                };
                let lit = shown == page || (page == Page::Wardrobe && shown == Page::Shop);
                (page, tr(name), icon, lit)
            })
            .collect()
    }

    fn on_page(&self, el: Stateful<Div>, page: Page, cx: &mut Context<Self>) -> Stateful<Div> {
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    if page == Page::Settings && this.page == Page::Settings {
                        this.go(this.behind);
                    } else {
                        this.go(page);
                    }
                    this.home_panel_open = false;
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_tab(&self, el: Stateful<Div>, tab: HomeTab, cx: &mut Context<Self>) -> Stateful<Div> {
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.home_tab = tab;
                    this.home_panel_open = true;
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_world(&self, el: Stateful<Div>, w: &World, cx: &mut Context<Self>) -> Stateful<Div> {
        if !self.can_start_selected() || self.worlds.busy.is_some() {
            return el;
        }
        let folder = w.folder.clone();
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.quick_play("--world", folder.clone());
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_server(&self, el: Stateful<Div>, s: &Server, cx: &mut Context<Self>) -> Stateful<Div> {
        let offline = self.multiplayer.reach.get(&s.ip) == Some(&Reach::Offline);
        if !self.can_join_selected() || offline {
            return el;
        }
        let ip = s.ip.clone();
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.quick_play("--server", ip.clone());
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_instance(
        &self,
        el: Stateful<Div>,
        i: &Instance,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let i = i.clone();
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.select_instance(&i);
                    this.go(Page::Play);
                    this.home_panel_open = false;
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_new_instance(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.open_instance_dialog(None);
                    cx.notify();
                })),
            &self.theme,
        )
    }

    fn on_shot(&self, el: Stateful<Div>, i: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.screenshots.viewing = Some(i);
                    this.screenshots.confirm_delete = false;
                    this.screenshots.note = None;
                    cx.notify();
                })),
            &self.theme,
        )
    }

    /// `el` opens the menu of instances.
    fn on_switch(&self, el: Stateful<Div>, cx: &mut Context<Self>) -> Stateful<Div> {
        keyboard(
            el.cursor_pointer()
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if this.closed_by_this_press(event) {
                        return;
                    }
                    this.instance_menu = !this.instance_menu;
                    cx.notify();
                })),
            &self.theme,
        )
    }

    // Parts most of the designs place.

    /// A world's picture filling `w` by `h`, or a globe on a quiet square.
    fn world_picture(&self, world: &World, w: f32, h: f32) -> AnyElement {
        let frame = div()
            .flex_none()
            .w(px(w))
            .h(px(h))
            .rounded(px(design::r(radius::CONTROL)))
            .overflow_hidden();
        match self.worlds.icons.get(&world.path) {
            Some(image) => frame
                .child(
                    img(image.clone())
                        .size_full()
                        .rounded(px(design::r(radius::CONTROL)))
                        .object_fit(ObjectFit::Cover),
                )
                .into_any_element(),
            None => frame
                .flex()
                .items_center()
                .justify_center()
                .bg(white(0.08))
                .child(ui::icon("earth", h * 0.5, white(ink::FAINT)))
                .into_any_element(),
        }
    }

    /// How a server answered: its dot, and "42 / 200" or a word.
    fn server_state(&self, s: &Server) -> (Tone, String) {
        match self.multiplayer.reach.get(&s.ip) {
            Some(Reach::Online { players, max }) => (Tone::Live, format!("{players} / {max}")),
            Some(Reach::Offline) => (Tone::Off, tr("Offline").into()),
            _ => (Tone::Off, "…".into()),
        }
    }

    /// Search, Settings and the player, for a frame's corner; `top` and `right` place its menu.
    fn tools(&mut self, tight: bool, top: f32, right: bool, cx: &mut Context<Self>) -> Div {
        let search = self.topbar_search(cx);
        let settings = self.topbar_settings(cx);
        let account = self.topbar_account(tight, top, right, cx);
        let sign_in = self.topbar_sign_in(tight, cx);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(4.))
            .child(search)
            .child(settings)
            .child(account)
            .children(sign_in)
    }

    /// A page inside a panel, for the designs whose ground no text can sit on.
    fn page_in_panel(&self, page: AnyElement) -> Div {
        div().flex().flex_col().flex_1().min_h_0().child(
            crate::glass::plate(design::r(radius::PANEL))
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .mx(px(24.))
                .mb(px(24.))
                .child(page),
        )
    }

    /// An instance's open tab: the way back, the tabs, then what is in it.
    fn design_section(&mut self, home: Home, cx: &mut Context<Self>) -> Div {
        let open = self.home_tab;
        if design::diary() {
            let body = self.home_tab_body(open, cx);
            return div()
                .px(px(28.))
                .pt(px(16.))
                .pb(px(28.))
                .child(tab_plate(body));
        }
        let icon = home
            .instance
            .as_ref()
            .map(|i| self.glass_instance_icon(i, 32.));
        let back = self.on_page(
            div()
                .id("section-back")
                .flex()
                .items_center()
                .gap(px(12.))
                .pr(px(12.))
                .rounded(px(design::r(radius::ROW)))
                .hover(|s| s.bg(white(0.06)))
                .child(
                    ui::icon("arrow-right-01", 20., white(ink::MUTED)).with_transformation(
                        gpui::Transformation::rotate(gpui::radians(std::f32::consts::PI)),
                    ),
                )
                .children(icon)
                .child(title(26., 1.25).child(home.name())),
            Page::Play,
            cx,
        );
        let mut tabs = div().flex().flex_wrap().gap_x(px(22.)).gap_y(px(4.));
        for (tab, count) in home.tabs {
            let on = tab == open;
            let (name, _) = glass_home_tabs::tab_label(tab);
            let el =
                div()
                    .id(SharedString::from(format!("section-{tab:?}")))
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .h(px(38.))
                    .border_b_2()
                    .border_color(if on {
                        accent_text()
                    } else {
                        gpui::transparent_black()
                    })
                    .child(
                        ui::text(14.5, MEDIUM, if on { ink::FULL } else { ink::MUTED })
                            .hover(|s| s.text_color(white(ink::FULL)))
                            .child(name),
                    )
                    .children(count.filter(|n| *n > 0).map(|n| {
                        ui::tabular(ui::text(13., LIGHT, ink::QUIET)).child(n.to_string())
                    }));
            tabs = tabs.child(self.on_tab(el, tab, cx));
        }
        let body = self.home_tab_body(open, cx);
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .px(px(40.))
            .pt(px(24.))
            .pb(px(32.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(back)
                    .child(home.play),
            )
            .child(tabs)
            .child(tab_plate(body))
    }

    /// A key pressed with nothing focused: the terminal's lines each have one.
    pub(crate) fn prompt_key(&mut self, key: &str, cx: &mut Context<Self>) -> bool {
        design::current() == Design::Prompt && prompt::key(self, key, cx)
    }
}

/// Lets a picture made here (a map, a wall) be drawn again until the size it is for changes.
struct Baked {
    size: (u32, u32),
    image: Arc<RenderImage>,
}

/// The image `make` gives for this many device pixels, from `slot` when it is there already.
fn baked(
    slot: &'static std::thread::LocalKey<RefCell<Option<Baked>>>,
    size: (u32, u32),
    window: &mut Window,
    make: impl FnOnce(u32, u32) -> Vec<[u8; 3]>,
) -> Arc<RenderImage> {
    slot.with_borrow_mut(|slot| {
        if let Some(kept) = slot.as_ref().filter(|b| b.size == size) {
            return kept.image.clone();
        }
        let texels = make(size.0, size.1);
        let mut buf = image::RgbaImage::new(size.0, size.1);
        for (out, [r, g, b]) in buf.pixels_mut().zip(texels) {
            // GPUI wants BGRA.
            *out = image::Rgba([b, g, r, 255]);
        }
        let image = Arc::new(RenderImage::new([image::Frame::new(buf)]));
        if let Some(old) = slot.replace(Baked {
            size,
            image: image.clone(),
        }) {
            let _ = window.drop_image(old.image);
        }
        image
    })
}
