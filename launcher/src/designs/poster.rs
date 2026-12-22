//! The Poster: a travel poster for the instance. A cobalt sky, a paper sun on the sea and the name
//! as large as it goes; the timetable beside it, in plain type on white.
use super::*;

const SEA: u32 = 0x1530ac;
const SUN: u32 = 0xffd43b;
/// The poster's share of the window.
const SHARE: f32 = 0.56;
/// And in a narrow one, where the pages need the room.
const NARROW: f32 = 0.46;

/// The sun, half set at `horizon` from the top of its (relative, cut) parent, `size` across.
fn sun(size: f32, horizon: gpui::DefiniteLength, left: f32) -> Div {
    let sky = ui::color(0x1c3fe0);
    // The evening's bands across it, wider towards the sea.
    let bands = (0..4).map(move |i| {
        let i = i as f32;
        div()
            .absolute()
            .left_0()
            .w_full()
            .top(px(size * (0.24 + 0.075 * i)))
            .h(px(size * (0.010 + 0.008 * i)))
            .bg(sky)
    });
    fill_parent()
        .child(
            div()
                .absolute()
                .left(px(left))
                .top(horizon)
                .mt(px(-size / 2.))
                .size(px(size))
                .child(fill_parent().rounded_full().bg(ui::color(SUN)))
                .children(bands),
        )
        .child(
            div()
                .absolute()
                .left_0()
                .top(horizon)
                .w_full()
                .h_full()
                .bg(ui::color(SEA)),
        )
}

pub(super) fn frame(
    l: &mut Launcher,
    page: AnyElement,
    home: bool,
    cx: &mut Context<Launcher>,
) -> Div {
    let share = if l.narrow() { NARROW } else { SHARE };
    let big = home && !l.home_panel_open;
    let mut pages = div().flex().items_center().gap(px(20.));
    let mut open = "";
    for (page, name, _, lit) in l.pages() {
        if lit {
            open = name;
        }
        let el = div()
            .id(SharedString::from(format!("poster-{name}")))
            .py(px(4.))
            .border_b_2()
            .border_color(if lit {
                white(1.)
            } else {
                gpui::transparent_black()
            })
            .child(
                ui::text(15., SEMI, if lit { 1. } else { ink::BODY })
                    .hover(|s| s.text_color(white(1.)))
                    .child(name),
            );
        pages = pages.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(true, 50., true, cx);
    let bar = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.))
        .child(pages)
        .child(tools);
    if big {
        return div().flex().flex_col().child(page).child(
            div()
                .absolute()
                .top(px(22.))
                .left(relative(share))
                .right_0()
                .pl(px(40.))
                .pr(px(28.))
                .child(bar),
        );
    }
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .h(px(116.))
                .child(
                    div()
                        .relative()
                        .overflow_hidden()
                        .w(relative(0.42))
                        .bg(accent())
                        .child(sun(150., relative(0.78), 290.))
                        .child(
                            title(66., 1.)
                                .absolute()
                                .left(px(44.))
                                .top(px(24.))
                                .text_color(gpui::white())
                                .child(open),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .px(px(32.))
                        .child(bar),
                ),
        )
        .child(page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let name = home.name();
    let share = if l.narrow() { NARROW } else { SHARE };
    let (few_worlds, few_servers) = if l.narrow() { (4, 3) } else { (5, 4) };
    // As large as its longest word lets it be.
    let longest = name.split_whitespace().map(|w| w.chars().count()).max();
    let room = l.window_width * share - 96.;
    let size = (room / (longest.unwrap_or(1) as f32 * 0.55)).clamp(64., 188.);
    let switch = l.on_switch(
        div()
            .id("poster-switch")
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(36.))
            .px(px(14.))
            .bg(gpui::white().opacity(0.16))
            .hover(|s| s.bg(gpui::white().opacity(0.26)))
            .child(
                ui::text(14., SEMI, 1.)
                    .text_color(gpui::white())
                    .child(tr("Change instance")),
            )
            .child(ui::icon("arrow-down-01", 16., gpui::white())),
        cx,
    );
    let switch = div()
        .relative()
        .child(switch)
        .children(l.instance_menu_at(44., false, cx));
    let left = div()
        .relative()
        .flex_none()
        .w(relative(share))
        .overflow_hidden()
        .bg(accent())
        .child(sun(
            l.window_width * 0.36,
            relative(0.70),
            l.window_width * 0.155,
        ))
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .size_full()
                .px(px(44.))
                .pt(px(26.))
                .pb(px(40.))
                .child(div().flex().child(switch))
                .child(
                    title(size, 0.92)
                        .mt(px(18.))
                        .text_color(gpui::white())
                        .line_clamp(3)
                        .child(name),
                )
                .child(div().flex_1())
                .child(
                    ui::text(17., MEDIUM, 1.)
                        .text_color(gpui::white())
                        .pb(px(16.))
                        .child(home.played()),
                )
                .child(
                    // Its own paper: the page's ink reads on it in every state of Play.
                    div()
                        .flex()
                        .child(div().p(px(10.)).bg(ui::color(0xf3f4ee)).child(home.play)),
                ),
        );

    let row = |id: String| {
        div()
            .id(SharedString::from(id))
            .flex()
            .items_baseline()
            .justify_between()
            .gap(px(16.))
            .py(px(6.))
            .border_b_1()
            .border_color(white(0.16))
            .hover(|s| s.border_color(white(1.)))
    };
    let head = |s: &'static str| {
        ui::text(14., SEMI, 1.)
            .text_color(accent_text())
            .pb(px(4.))
            .child(s)
    };
    let mut worlds = div().flex().flex_col().child(head(tr("Worlds")));
    for (i, w) in home.worlds.iter().take(few_worlds).enumerate() {
        let el = row(format!("poster-world-{i}"))
            .child(title(25., 1.3).min_w_0().truncate().child(w.name.clone()))
            .child(
                ui::text(14., LIGHT, ink::STRONG)
                    .flex_none()
                    .child(glass_home::last_played(w.last_played)),
            );
        worlds = worlds.child(l.on_world(el, w, cx));
    }
    let mut servers = div().flex().flex_col().child(head(tr("Servers")));
    for (i, (s, _)) in home.servers.iter().take(few_servers).enumerate() {
        let (_, state) = l.server_state(s);
        let el = row(format!("poster-server-{i}"))
            .child(title(19., 1.35).min_w_0().truncate().child(s.name.clone()))
            .child(
                ui::tabular(ui::text(14., LIGHT, ink::STRONG))
                    .flex_none()
                    .child(state),
            );
        servers = servers.child(l.on_server(el, s, cx));
    }
    let mut holds = div().flex().flex_wrap().gap_x(px(20.)).gap_y(px(4.));
    for (tab, count) in &home.tabs {
        if matches!(tab, HomeTab::Worlds | HomeTab::Multiplayer) {
            continue;
        }
        let (name, _) = glass_home_tabs::tab_label(*tab);
        let label = match count {
            Some(n) if *n > 0 => format!("{name} {n}"),
            _ => name.to_string(),
        };
        holds = holds.child(
            l.on_tab(
                div()
                    .id(SharedString::from(format!("poster-tab-{tab:?}")))
                    .child(
                        ui::text(15., SEMI, 1.)
                            .hover(|s| s.text_color(accent_text()))
                            .child(label),
                    ),
                *tab,
                cx,
            ),
        );
    }
    let version = l.version_badge(cx);
    div().flex().child(left).child(
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .justify_between()
            .gap(px(20.))
            .pl(px(40.))
            .pr(px(36.))
            .pt(px(100.))
            .pb(px(40.))
            .child(worlds)
            .child(servers)
            .child(div().flex().children(version))
            .child(holds),
    )
}
