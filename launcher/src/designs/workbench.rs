//! The Workbench: verdigris and copper, a dense screen for someone with many instances. The
//! instances stay in view at the left; the chosen one's worlds, servers and screenshots are
//! all on its page, in ruled columns rather than cards.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mark = l.horizon_mark(24.);
    let mut side = side(236.).child(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(8.))
            .pb(px(16.))
            .child(mark)
            .child(title(17., 1.3).child("Horizon")),
    );
    for (page, name, icon, lit) in l.pages() {
        let el = row(SharedString::from(format!("side-{name}")), lit)
            .child(ui::icon(
                icon,
                17.,
                if lit {
                    accent_text()
                } else {
                    white(ink::MUTED)
                },
            ))
            .child(ui::text(14., MEDIUM, if lit { ink::FULL } else { ink::SOFT }).child(name));
        side = side.child(l.on_page(el, page, cx));
    }
    let (head, rows) = instances(l, cx);
    let tools = l.tools(true, -48., false, cx);
    let side = side.child(head).child(rows).child(
        div()
            .pt(px(10.))
            .border_t_1()
            .border_color(white(0.08))
            .child(tools),
    );
    div().flex().child(side).child(
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(page),
    )
}

/// The column at the window's left.
pub(super) fn side(width: f32) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width))
        .h_full()
        .px(px(12.))
        .pt(px(18.))
        .pb(px(12.))
        .bg(ui::color(0x0e1916))
        .border_r_1()
        .border_color(white(0.08))
}

/// The instances, under their heading with its +; the list takes what height is left.
pub(super) fn instances(l: &mut Launcher, cx: &mut Context<Launcher>) -> (Div, Stateful<Div>) {
    let new = l.on_new_instance(
        div()
            .id("side-new")
            .p(px(4.))
            .rounded(px(4.))
            .hover(|s| s.bg(white(0.08)))
            .tooltip(ui::tip(tr("New instance")))
            .child(ui::icon("plus-sign", 15., white(ink::MUTED))),
        cx,
    );
    let head = div()
        .flex()
        .items_center()
        .justify_between()
        .mt(px(22.))
        .pl(px(10.))
        .pr(px(4.))
        .pb(px(4.))
        .child(ui::text(12.5, MEDIUM, ink::BODY).child(tr("Instances")))
        .child(new);
    let chosen = l.selected_instance().map(|i| i.id.clone());
    let list: Vec<Instance> = (l.instances.list.iter())
        .filter(|i| matches!(i.kind, InstanceKind::Default | InstanceKind::Own))
        .cloned()
        .collect();
    // The diary designs' rows are the chosen instance's on every page.
    let on_home = design::diary() || l.shown_page() == Page::Play;
    let mut rows = div()
        .id("side-instances")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll();
    for i in list {
        let lit = on_home && chosen.as_ref() == Some(&i.id);
        let icon = l.glass_instance_icon(&i, 22.);
        let el = row(SharedString::from(format!("side-{}", i.id)), lit)
            .child(icon)
            .child(
                ui::text(14., MEDIUM, if lit { ink::FULL } else { ink::SOFT })
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(i.name.clone()),
            )
            .child(
                ui::tabular(ui::text(12., LIGHT, ink::QUIET))
                    .child(format!("{} h", i.played.as_secs() / 3600)),
            );
        rows = rows.child(l.on_instance(el, &i, cx));
    }
    (head, rows)
}

pub(super) fn row(id: SharedString, lit: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.))
        .h(px(34.))
        .px(px(10.))
        .rounded(px(if design::current() == Design::Skyline {
            12.
        } else {
            5.
        }))
        .when(lit, |d| d.bg(accent().opacity(0.16)))
        .when(!lit, |d| d.hover(|s| s.bg(white(0.05))))
}

/// A column's heading, opening the tab it is of.
fn head(
    l: &Launcher,
    tab: HomeTab,
    count: Option<usize>,
    cx: &mut Context<Launcher>,
) -> Stateful<Div> {
    let (name, _) = glass_home_tabs::tab_label(tab);
    l.on_tab(
        div()
            .id(SharedString::from(format!("bench-{tab:?}")))
            .flex()
            .items_center()
            .gap(px(8.))
            .h(px(40.))
            .child(title(15., 1.3).child(name))
            .children(count.map(|n| ui::text(13., LIGHT, ink::QUIET).child(n.to_string())))
            .child(div().flex_1())
            .child(ui::icon("arrow-right-01", 15., white(ink::DIM))),
        tab,
        cx,
    )
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let icon = home
        .instance
        .as_ref()
        .map(|i| l.glass_instance_icon(i, 48.));
    let version = l.version_badge(cx);
    let top = div()
        .flex()
        .items_center()
        .gap(px(16.))
        .px(px(28.))
        .py(px(18.))
        .border_b_1()
        .border_color(white(0.08))
        .children(icon)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(title(25., 1.2).truncate().child(home.name()))
                .child(
                    ui::text(13., LIGHT, ink::MUTED)
                        .truncate()
                        .child(home.played()),
                ),
        )
        .children(version)
        .child(home.play);

    let mut worlds =
        div()
            .flex()
            .flex_col()
            .child(head(l, HomeTab::Worlds, Some(home.worlds.len()), cx));
    for (i, w) in home.worlds.iter().take(6).enumerate() {
        let cell = |width: f32, s: String| {
            ui::tabular(ui::text(13., LIGHT, ink::MUTED))
                .flex_none()
                .w(px(width))
                .truncate()
                .child(s)
        };
        let el = div()
            .id(SharedString::from(format!("bench-world-{i}")))
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(46.))
            .border_t_1()
            .border_color(white(0.07))
            .hover(|s| s.bg(white(0.04)))
            .child(l.world_picture(w, 30., 30.))
            .child(
                ui::text(14., MEDIUM, ink::FULL)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(w.name.clone()),
            )
            .when(!l.narrow(), |d| {
                d.child(cell(74., tr(w.mode).to_string()))
                    .child(cell(58., megabytes(w.size)))
            })
            .child(cell(92., glass_home::last_played(w.last_played)));
        worlds = worlds.child(l.on_world(el, w, cx));
    }
    let mut shots =
        div()
            .flex()
            .flex_col()
            .child(head(l, HomeTab::Screenshots, Some(home.shots.len()), cx));
    let mut strip = div().grid().grid_cols(3).gap(px(8.));
    for (i, shot) in home.shots.iter().take(6).enumerate() {
        let picture = l.shot_picture(&shot.path, cx);
        strip = strip.child(
            l.on_shot(
                div()
                    .id(SharedString::from(format!("bench-shot-{i}")))
                    .aspect_ratio(16. / 9.)
                    .rounded(px(5.))
                    .overflow_hidden()
                    .hover(|s| s.opacity(0.85))
                    .child(picture),
                i,
                cx,
            ),
        );
    }
    shots = shots.child(strip);

    let mut servers =
        div()
            .flex()
            .flex_col()
            .child(head(l, HomeTab::Multiplayer, Some(home.servers.len()), cx));
    for (i, (s, _)) in home.servers.iter().take(5).enumerate() {
        let (tone, state) = l.server_state(s);
        let el = div()
            .id(SharedString::from(format!("bench-server-{i}")))
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(38.))
            .border_t_1()
            .border_color(white(0.07))
            .hover(|s| s.bg(white(0.04)))
            .child(ui::dot(tone))
            .child(
                ui::text(14., MEDIUM, ink::FULL)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(s.name.clone()),
            )
            .child(ui::tabular(ui::text(13., LIGHT, ink::MUTED)).child(state));
        servers = servers.child(l.on_server(el, s, cx));
    }
    let mut more = div().flex().flex_col();
    for (tab, count) in &home.tabs {
        if matches!(
            tab,
            HomeTab::Mods | HomeTab::Packs | HomeTab::Shaders | HomeTab::Console
        ) {
            more = more.child(
                head(l, *tab, count.filter(|n| *n > 0), cx)
                    .border_t_1()
                    .border_color(white(0.07)),
            );
        }
    }
    div().flex().flex_col().child(top).child(
        div()
            .flex()
            .flex_1()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(14.))
                    .px(px(28.))
                    .py(px(12.))
                    .child(worlds)
                    .child(shots),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(312.))
                    .gap(px(10.))
                    .px(px(24.))
                    .py(px(12.))
                    .border_l_1()
                    .border_color(white(0.08))
                    .child(servers)
                    .child(more),
            ),
    )
}
