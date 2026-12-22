//! The Gazette: a newspaper on salmon stock. The instance is the lead story under its newest
//! screenshot, with the older ones as its pictures; worlds, servers and the other instances are
//! the listings beside it.
use super::*;

fn serif(size: f32, line: f32) -> Div {
    div()
        .font_family(horizon_theme::SERIF)
        .text_size(px(size))
        .line_height(px((size * line).round()))
        .text_color(white(ink::FULL))
}

/// The masthead's double rule: a thick line over a thin one.
fn double() -> Div {
    div()
        .flex()
        .flex_col()
        .flex_none()
        .gap(px(2.))
        .child(div().h(px(3.)).bg(white(1.)))
        .child(div().h(px(1.)).bg(white(1.)))
}

pub(super) fn frame(
    l: &mut Launcher,
    page: AnyElement,
    home: bool,
    cx: &mut Context<Launcher>,
) -> Div {
    let big = home && !l.home_panel_open;
    let mut pages = div().flex().items_center().gap(px(26.));
    for (page, name, _, lit) in l.pages() {
        let el = div().id(SharedString::from(format!("paper-{name}"))).child(
            serif(17., 1.4)
                .when(lit, |d| d.font_weight(BOLD).underline())
                .hover(|s| s.text_color(accent_text()))
                .child(name),
        );
        pages = pages.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(false, 48., true, cx);
    let date = chrono::Local::now().format("%A %-d %B %Y").to_string();
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .px(px(44.))
                .pt(px(if big { 14. } else { 10. }))
                .when(big, |d| {
                    d.child(
                        serif(68., 1.05)
                            .font_weight(BOLD)
                            .text_center()
                            .pb(px(10.))
                            .child(tr("The Horizon Gazette")),
                    )
                })
                .child(double())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .h(px(46.))
                        .child(div().flex_1().child(if big {
                            serif(15., 1.4).italic().child(date)
                        } else {
                            serif(22., 1.3)
                                .font_weight(BOLD)
                                .child(tr("The Horizon Gazette"))
                        }))
                        .child(pages)
                        .child(div().flex().flex_1().justify_end().child(tools)),
                )
                .child(rule(1.)),
        )
        .child(page)
}

fn heading(text: impl Into<SharedString>) -> Div {
    serif(21., 1.2).font_weight(BOLD).child(text.into())
}

fn column() -> Div {
    div().flex().flex_col().px(px(20.))
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let side = picture_cache::Look::Fit(l.window_side());
    let lead = home.shots.first().map(|shot| {
        let picture = l.picture(&shot.path, side, cx);
        l.on_shot(
            div()
                .id("paper-lead")
                .w_full()
                .h(px(262.))
                .overflow_hidden()
                .bg(white(0.1))
                .children(picture.map(|p| img(p).size_full().object_fit(ObjectFit::Cover))),
            0,
            cx,
        )
    });
    let name = div()
        .relative()
        .child(
            l.on_switch(
                div()
                    .id("paper-name")
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(10.))
                    .child(serif(58., 1.05).font_weight(BOLD).child(home.name()))
                    .child(ui::icon("arrow-down-01", 20., white(ink::QUIET))),
                cx,
            ),
        )
        .children(l.instance_menu_at(66., false, cx));
    let version = l.version_badge(cx);
    let mut pictures = div().flex().gap(px(12.)).mt(px(22.));
    for (n, shot) in home.shots.iter().enumerate().skip(1).take(3) {
        let picture = l.shot_picture(&shot.path, cx);
        pictures = pictures.child(
            l.on_shot(
                div()
                    .id(SharedString::from(format!("paper-shot-{n}")))
                    .flex_1()
                    .h(px(112.))
                    .overflow_hidden()
                    .hover(|s| s.opacity(0.85))
                    .child(picture),
                n,
                cx,
            ),
        );
    }
    let story = column()
        .flex_1()
        .min_w_0()
        .children(lead)
        .child(div().flex().justify_center().mt(px(12.)).child(name))
        .child(serif(18., 1.35).italic().text_center().child(home.played()))
        .child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .gap(px(6.))
                .mt(px(16.))
                .child(home.play)
                .children(version.filter(|_| !l.narrow())),
        )
        .child(pictures);

    let mut worlds = column()
        .w(px(if l.narrow() { 214. } else { 272. }))
        .flex_none()
        .pl_0()
        .child(heading(tr("Worlds")));
    for (i, w) in home.worlds.iter().take(6).enumerate() {
        let el = div()
            .id(SharedString::from(format!("paper-world-{i}")))
            .flex()
            .gap(px(12.))
            .py(px(9.))
            .when(i > 0, |d| d.border_t_1().border_color(white(0.25)))
            .hover(|s| s.bg(white(0.05)))
            .child(l.world_picture(w, 46., 46.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(serif(18., 1.25).truncate().child(w.name.clone()))
                    .child(
                        serif(14.5, 1.4)
                            .italic()
                            .text_color(white(ink::STRONG))
                            .truncate()
                            .child(facts(w)),
                    ),
            );
        worlds = worlds.child(l.on_world(el, w, cx));
    }

    let mut right = column()
        .w(px(if l.narrow() { 240. } else { 284. }))
        .flex_none()
        .pr_0();
    right = right.child(heading(tr("Servers")));
    for (i, (s, _)) in home.servers.iter().take(5).enumerate() {
        let (_, state) = l.server_state(s);
        let el = div()
            .id(SharedString::from(format!("paper-server-{i}")))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .py(px(5.))
            .when(i > 0, |d| d.border_t_1().border_color(white(0.25)))
            .hover(|s| s.bg(white(0.05)))
            .child(serif(16.5, 1.35).truncate().child(s.name.clone()))
            .child(serif(15., 1.35).italic().flex_none().child(state));
        right = right.child(l.on_server(el, s, cx));
    }
    let chosen = home.instance.as_ref().map(|i| i.id.clone());
    let others: Vec<_> = (home.instances.iter())
        .filter(|i| Some(&i.id) != chosen.as_ref())
        .take(5)
        .collect();
    if !others.is_empty() {
        right = right
            .child(div().pt(px(16.)).pb(px(12.)).child(rule(1.)))
            .child(heading(tr("Instances")));
    }
    for (n, i) in others.into_iter().enumerate() {
        let icon = l.glass_instance_icon(i, 24.);
        let el = div()
            .id(SharedString::from(format!("paper-instance-{n}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .py(px(6.))
            .when(n > 0, |d| d.border_t_1().border_color(white(0.25)))
            .hover(|s| s.bg(white(0.05)))
            .child(icon)
            .child(
                serif(16.5, 1.35)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(i.name.clone()),
            )
            .child(
                serif(15., 1.35)
                    .italic()
                    .flex_none()
                    .child(instances::play_time(i.played)),
            );
        right = right.child(l.on_instance(el, i, cx));
    }
    let mut index = div()
        .flex()
        .flex_none()
        .items_center()
        .justify_between()
        .mx(px(44.))
        .py(px(10.))
        .border_t_1()
        .border_color(white(1.));
    for (tab, count) in &home.tabs {
        let (name, _) = glass_home_tabs::tab_label(*tab);
        let label = match count {
            Some(n) if *n > 0 => format!("{name}, {n}"),
            _ => name.to_string(),
        };
        index = index.child(
            l.on_tab(
                div()
                    .id(SharedString::from(format!("paper-tab-{tab:?}")))
                    .child(
                        serif(16., 1.4)
                            .hover(|s| s.text_color(accent_text()))
                            .child(label),
                    ),
                *tab,
                cx,
            ),
        );
    }
    let line = || div().flex_none().w(px(1.)).bg(white(0.45));
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_1()
                .px(px(44.))
                .py(px(18.))
                .child(worlds)
                .child(line())
                .child(story)
                .child(line())
                .child(right),
        )
        .child(index)
}
