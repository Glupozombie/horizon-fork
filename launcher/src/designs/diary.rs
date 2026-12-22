//! What the diary designs (Journal, Scrapbook, Nightfall, Logbook, Skyline) share. They have no
//! bar of pages: one column stays beside everything, with the instance, Play and a row for each
//! thing the instance holds. Browse is the other half of those rows: the open one drops down what
//! is installed and what can be found; an empty one opens on what can be found. Hosting a
//! server is with the servers, data packs with the worlds, and the wardrobe with the accounts.
use super::*;
use chrono::NaiveDate;
use horizon_launcher::browser::Kind as Find;
use std::time::SystemTime;

/// Where a press leads.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum To {
    /// A tab of the instance; Overview is the diary itself.
    Tab(HomeTab),
    /// Browse, on a kind.
    Find(Find),
    Page(Page),
}

pub(super) struct Row {
    pub name: &'static str,
    pub icon: &'static str,
    pub lit: bool,
    to: To,
}

/// What can be found for a tab.
fn found_for(tab: HomeTab) -> Option<Find> {
    match tab {
        HomeTab::Mods => Some(Find::Mod),
        HomeTab::Packs => Some(Find::ResourcePack),
        HomeTab::Shaders => Some(Find::Shader),
        _ => None,
    }
}

/// The tab a kind of Browse belongs to.
fn tab_of(kind: Find) -> HomeTab {
    match kind {
        Find::Mod | Find::Modpack => HomeTab::Mods,
        Find::ResourcePack => HomeTab::Packs,
        Find::Shader => HomeTab::Shaders,
        Find::DataPack => HomeTab::Worlds,
    }
}

/// The row a tab opens: its list, or Browse when the list is known to be empty.
fn opens(tab: HomeTab, count: Option<usize>) -> To {
    match found_for(tab) {
        Some(kind) if count == Some(0) => To::Find(kind),
        _ => To::Tab(tab),
    }
}

/// The tab that what is drawn belongs to; None on the diary and on the pages outside it.
fn section(l: &Launcher) -> Option<HomeTab> {
    match l.shown_page() {
        Page::Play => l.home_panel_open.then_some(l.home_tab),
        Page::Mods => Some(tab_of(l.mods.kind)),
        Page::Servers => Some(HomeTab::Multiplayer),
        _ => None,
    }
}

pub(super) fn rows(l: &mut Launcher, cx: &mut Context<Launcher>) -> Vec<Row> {
    let open = section(l);
    let diary = l.shown_page() == Page::Play && open.is_none();
    let mut rows = vec![Row {
        name: tr("Resume"),
        icon: "clock",
        lit: diary,
        to: To::Tab(HomeTab::Overview),
    }];
    for (tab, count) in l.home_tab_list(cx) {
        if tab == HomeTab::Overview {
            continue;
        }
        let (name, icon) = glass_home_tabs::tab_label(tab);
        rows.push(Row {
            name,
            icon,
            lit: open == Some(tab),
            to: opens(tab, count),
        });
    }
    rows
}

fn on(l: &Launcher, el: Stateful<Div>, to: To, cx: &mut Context<Launcher>) -> Stateful<Div> {
    keyboard(
        el.cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.content_scroll = Scrollbar::default();
                match to {
                    To::Tab(tab) => {
                        this.go(Page::Play);
                        this.home_tab = tab;
                        this.home_panel_open = tab != HomeTab::Overview;
                    }
                    To::Find(kind) => {
                        // A project's page left open gives way to the list.
                        this.mods.browse.open = None;
                        this.mods_set_kind(kind);
                        this.go(Page::Mods);
                    }
                    To::Page(page) => this.go(page),
                }
                cx.notify();
            })),
        &l.theme,
    )
}

pub(super) fn on_row(
    l: &Launcher,
    el: Stateful<Div>,
    row: &Row,
    cx: &mut Context<Launcher>,
) -> Stateful<Div> {
    on(l, el, row.to, cx)
}

/// The ways to look at a tab: what is there, what can be found.
fn ways(l: &Launcher, tab: HomeTab) -> Vec<(&'static str, To)> {
    let find = |kind| (tr("Browse"), To::Find(kind));
    match tab {
        HomeTab::Mods => (l.has_mods_tab())
            .then_some((tr("Installed"), To::Tab(tab)))
            .into_iter()
            .chain([find(Find::Mod), (tr("Modpacks"), To::Find(Find::Modpack))])
            .collect(),
        HomeTab::Packs => vec![(tr("Installed"), To::Tab(tab)), find(Find::ResourcePack)],
        HomeTab::Shaders => vec![(tr("Installed"), To::Tab(tab)), find(Find::Shader)],
        HomeTab::Worlds => vec![
            (tr("Worlds"), To::Tab(tab)),
            (tr("Data packs"), To::Find(Find::DataPack)),
        ],
        HomeTab::Multiplayer => vec![
            (tr("Join"), To::Tab(tab)),
            (tr("Host"), To::Page(Page::Servers)),
        ],
        _ => Vec::new(),
    }
}

/// The open row's ways, dropped down under it: `inset` px in, where the row's name starts. None
/// under the other rows and under a row with only itself to show.
pub(super) fn under(
    l: &Launcher,
    row: &Row,
    inset: f32,
    cx: &mut Context<Launcher>,
) -> Option<AnyElement> {
    let tab = section(l).filter(|_| row.lit)?;
    let ways = ways(l, tab);
    if ways.is_empty() {
        return None;
    }
    let now = match l.shown_page() {
        Page::Play => To::Tab(l.home_tab),
        Page::Mods => To::Find(l.mods.kind),
        page => To::Page(page),
    };
    let high = ways.len() as f32 * (WAY + 2.) + 6.;
    let list = div()
        .flex()
        .flex_col()
        .gap(px(2.))
        .pt(px(4.))
        .pl(px(inset))
        .children(ways.into_iter().map(|(name, to)| {
            let lit = to == now;
            let el = div()
                .id(SharedString::from(format!("way-{name}")))
                .flex()
                .flex_none()
                .items_center()
                .gap(px(10.))
                .h(px(WAY))
                .px(px(10.))
                .rounded(px(design::r(9.)))
                .when(lit, |d| d.bg(white(0.08)))
                .when(!lit, |d| d.hover(|s| s.bg(white(0.05))))
                .child(div().size(px(6.)).rounded_full().bg(match lit {
                    true => accent_text(),
                    false => white(0.25),
                }))
                .child(
                    ui::text(14., MEDIUM, if lit { ink::FULL } else { ink::BODY })
                        .flex_1()
                        .truncate()
                        .child(name),
                );
            on(l, el, to, cx)
        }));
    Some(
        div()
            .flex_none()
            .overflow_hidden()
            .child(list)
            .with_animation(
                SharedString::from(format!("ways-{}", row.name)),
                crate::motion::eased(horizon_theme::QUICK),
                move |d, t| d.h(px(high * t)).opacity(t),
            )
            .into_any_element(),
    )
}

/// The height of a way.
const WAY: f32 = 32.;

/// The open section's name.
pub(super) fn head(l: &Launcher) -> Option<Div> {
    let name = match (section(l), l.shown_page()) {
        (Some(tab), _) => glass_home_tabs::tab_label(tab).0,
        (_, Page::Wardrobe) => tr("Wardrobe"),
        (_, Page::Shop) => tr("Shop"),
        (_, Page::Versions) => tr("Versions"),
        _ => return None,
    };
    Some(bar().child(title(32., 1.25).child(name)))
}

fn bar() -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .gap(px(20.))
        .px(px(28.))
        .pt(px(24.))
        .pb(px(12.))
}

/// The column at the left, and beside it the page under its section's name.
pub(super) fn beside(rail: Div, head: Option<Div>, page: AnyElement) -> Div {
    div().flex().child(rail).child(
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .children(head)
            .child(page),
    )
}

/// Play for the selected instance, on any page; None while no version is installed.
pub(super) fn play(l: &mut Launcher, cx: &mut Context<Launcher>) -> Option<Div> {
    let java = l.selected_instance().is_some_and(|i| i.java.is_some());
    let tag = (l.selected().cloned()).or_else(|| java.then(String::new))?;
    let ready = java || backend::is_prepared(&tag);
    Some(l.play_group(&tag, ready, cx))
}

/// The instance's name at the largest size its longest word fits `room` in, opening the menu of
/// instances under it.
pub(super) fn name(l: &mut Launcher, room: f32, largest: f32, cx: &mut Context<Launcher>) -> Div {
    let name =
        (l.selected_instance()).map_or_else(|| tr("Horizon").to_string(), |i| i.name.clone());
    let longest = name.split_whitespace().map(|w| w.chars().count()).max();
    let size = (room / (longest.unwrap_or(1) as f32 * 0.58)).clamp(20., largest);
    let el = div()
        .id("diary-name")
        .flex()
        .items_center()
        .gap(px(8.))
        .child(title(size, 1.04).min_w_0().line_clamp(2).child(name))
        .child(ui::icon("arrow-down-01", 20., white(ink::BODY)));
    div()
        .child(l.on_switch(el, cx))
        .child(div().relative().children(l.instance_menu_at(6., false, cx)))
}

pub(super) fn played(l: &Launcher) -> String {
    (l.selected_instance())
        .map(instances_page::played_line)
        .unwrap_or_default()
}

/// The column's foot, `room` px wide: the player at its left end, by name where that fits, and
/// Settings at its right.
pub(super) fn foot(l: &mut Launcher, room: f32, cx: &mut Context<Launcher>) -> Div {
    // The face, the arrow and Settings, with the space around them.
    const REST: f32 = 134.;
    let name = l.who_plays().0;
    let wide = ui::text_width(cx, &name, design::font(), 14., SEMI);
    let account = l.topbar_account(wide > room - REST, -48., false, cx);
    let sign_in = l.topbar_sign_in(true, cx);
    let settings = l.topbar_settings(cx);
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.))
        .child(account)
        .children(sign_in)
        .child(div().flex_1())
        .child(settings)
}

/// A world the player left off in, or a server they were in.
enum Left {
    World(World),
    Server(Server, Option<Arc<Image>>),
}

pub(super) struct Entry {
    at: SystemTime,
    left: Left,
}

impl Entry {
    pub fn name(&self) -> String {
        match &self.left {
            Left::World(w) => w.name.clone(),
            Left::Server(s, _) => s.name.clone(),
        }
    }

    pub fn kind(&self) -> &'static str {
        match &self.left {
            Left::World(_) => tr("Singleplayer"),
            Left::Server(..) => tr("Multiplayer"),
        }
    }

    /// A world's mode, or how many play on the server; None before it answered.
    pub fn state(&self, l: &Launcher) -> Option<String> {
        match &self.left {
            Left::World(w) => Some(tr(w.mode).into()),
            Left::Server(s, _) => (l.multiplayer.reach.get(&s.ip))
                .filter(|reach| **reach != Reach::Asking)
                .map(|_| l.server_state(s).1),
        }
    }

    /// "Singleplayer · Survival", "Multiplayer · 42 / 200".
    pub fn line(&self, l: &Launcher) -> String {
        match self.state(l) {
            Some(state) => format!("{} · {state}", self.kind()),
            None => self.kind().into(),
        }
    }

    /// The version a world was last in.
    pub fn version(&self) -> String {
        match &self.left {
            Left::World(w) => w.version.clone().unwrap_or_default(),
            Left::Server(..) => String::new(),
        }
    }

    /// The time of its day it was opened last.
    pub fn clock(&self) -> String {
        chrono::DateTime::<chrono::Local>::from(self.at)
            .format("%H:%M")
            .to_string()
    }

    /// Whether a press goes back into it: a server that didn't answer has nowhere to go.
    pub fn open(&self, l: &Launcher) -> bool {
        match &self.left {
            Left::World(_) => l.can_start_selected(),
            Left::Server(s, _) => {
                l.can_join_selected() && l.multiplayer.reach.get(&s.ip) != Some(&Reach::Offline)
            }
        }
    }

    pub fn picture(&self, l: &Launcher, side: f32) -> AnyElement {
        match &self.left {
            Left::World(w) => l.world_picture(w, side, side),
            Left::Server(_, icon) => {
                let round = px(design::r(radius::CONTROL));
                let frame = div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(side))
                    .rounded(round);
                match icon {
                    Some(icon) => frame.child(img(icon.clone()).size_full().rounded(round)),
                    None => frame.bg(accent().opacity(0.18)).child(ui::icon(
                        "user-multiple-02",
                        side * 0.46,
                        accent_text(),
                    )),
                }
                .into_any_element()
            }
        }
    }

    /// A press goes back into the world, or joins the server again.
    pub fn on(&self, l: &Launcher, el: Stateful<Div>, cx: &mut Context<Launcher>) -> Stateful<Div> {
        match &self.left {
            Left::World(w) => l.on_world(el, w, cx),
            Left::Server(s, _) => l.on_server(el, s, cx),
        }
    }
}

/// What was played on a day, the last first.
pub(super) struct Day {
    pub date: NaiveDate,
    pub entries: Vec<Entry>,
}

/// How many worlds and servers there are to resume: the rest are in their own lists.
const RECENT: usize = 24;

/// The worlds and the servers by the day they were last played, the newest first. A server no
/// longer listed, or joined by its address, goes by that.
pub(super) fn days(l: &Launcher, worlds: Vec<World>) -> Vec<Day> {
    use horizon_launcher::server_list::same_address;
    let mut entries: Vec<Entry> = (worlds.into_iter())
        .map(|w| Entry {
            at: w.last_played,
            left: Left::World(w),
        })
        .collect();
    let mut seen: Vec<String> = Vec::new();
    for joined in &l.multiplayer.joined {
        // The official server moved: a join of an old address is one of it.
        let moved = (l.links.official_server_previous.iter()).any(|a| same_address(a, &joined.ip));
        let ip = if moved {
            &l.links.official_server
        } else {
            &joined.ip
        };
        if seen.iter().any(|s| same_address(s, ip)) {
            continue;
        }
        seen.push(ip.clone());
        let listed = (l.multiplayer.list.iter()).find(|(s, _)| same_address(&s.ip, ip));
        let (server, icon) = match listed {
            Some((s, icon)) => (s.clone(), icon.clone()),
            // A world opened to this computer, gone with its game.
            None if is_local(ip) => continue,
            None => (
                Server {
                    name: ip.clone(),
                    ip: ip.clone(),
                    icon: None,
                },
                None,
            ),
        };
        entries.push(Entry {
            at: joined.at,
            left: Left::Server(server, icon),
        });
    }
    entries.sort_by_key(|e| std::cmp::Reverse(e.at));
    entries.truncate(RECENT);
    let mut days: Vec<Day> = Vec::new();
    for entry in entries {
        let date = chrono::DateTime::<chrono::Local>::from(entry.at).date_naive();
        match days.last_mut().filter(|d| d.date == date) {
            Some(day) => day.entries.push(entry),
            None => days.push(Day {
                date,
                entries: vec![entry],
            }),
        }
    }
    days
}

fn is_local(ip: &str) -> bool {
    ip == "localhost"
        || ip.starts_with("localhost:")
        || ip.starts_with("127.")
        || ip.contains("::1")
}

pub(super) fn day_name(day: NaiveDate) -> String {
    match (chrono::Local::now().date_naive() - day).num_days() {
        0 => tr("Today").into(),
        1 => tr("Yesterday").into(),
        2..=6 => day.format("%A").to_string(),
        _ => day.format("%-d %B").to_string(),
    }
}

/// A new instance's Resume, before anything was played.
pub(super) fn blank() -> Div {
    ui::text(16., LIGHT, ink::STRONG).child(tr(
        "The worlds you play and the servers you join appear here.",
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With no Browse page to go to, every kind of it opens from a row, and an empty list opens
    /// on what can be found instead of on nothing.
    #[test]
    fn browse_is_in_the_rows() {
        assert!(tab_of(Find::Modpack) == HomeTab::Mods);
        assert!(tab_of(Find::DataPack) == HomeTab::Worlds);
        assert!(opens(HomeTab::Mods, Some(0)) == To::Find(Find::Mod));
        assert!(opens(HomeTab::Shaders, Some(0)) == To::Find(Find::Shader));
        assert!(opens(HomeTab::Packs, Some(3)) == To::Tab(HomeTab::Packs));
        // Not read yet is not empty.
        assert!(opens(HomeTab::Mods, None) == To::Tab(HomeTab::Mods));
        assert!(opens(HomeTab::Worlds, Some(0)) == To::Tab(HomeTab::Worlds));
    }
}
