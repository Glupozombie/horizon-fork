//! The Skyline: all four at once. The Journal's days stand side by side on a line, as the Shelf's
//! instances do, over the Dock's sunset; the Workbench's column holds the rest, and what can be
//! pressed takes the instance's colour.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mut list = div().flex().flex_col();
    for row in diary::rows(l, cx) {
        let el = workbench::row(SharedString::from(format!("sky-{}", row.name)), false)
            .h(px(36.))
            .pr(px(4.))
            .when(row.lit, |d| d.bg(white(0.12)))
            .child(ui::icon(
                row.icon,
                17.,
                if row.lit {
                    accent_text()
                } else {
                    white(ink::BODY)
                },
            ))
            .child(
                ui::text(14.5, MEDIUM, 1.)
                    .flex_1()
                    .truncate()
                    .child(row.name),
            )
            .child(diary::row_end(l, &row, cx));
        list = list.child(diary::on_row(l, el, &row, cx));
    }
    let (instances_head, instances) = workbench::instances(l, cx);
    let foot = diary::foot(l, cx);
    // Play is by the name on the diary, and stays in the column on the other pages.
    let away = l.shown_page() != Page::Play || l.home_panel_open;
    let play = away.then(|| diary::play(l, cx)).flatten();
    let mark = l.horizon_mark(26.);
    let rail = crate::glass::plate(24.)
        .flex_none()
        .w(px(252.))
        .m(px(16.))
        .mr_0()
        .child(
            div()
                .relative()
                .flex()
                .flex_col()
                .size_full()
                .px(px(10.))
                .pt(px(18.))
                .pb(px(10.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .px(px(10.))
                        .pb(px(16.))
                        .child(mark)
                        .child(title(18., 1.3).child("Horizon")),
                )
                .child(list)
                .child(instances_head)
                .child(instances)
                .children(play.map(|play| div().flex().px(px(6.)).pt(px(10.)).child(play)))
                .child(foot.pt(px(8.))),
        );
    let head = diary::head(l, cx);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let room = l.window_width - 268. - 72.;
    let name = diary::name(l, room, 92., cx);
    let version = l.version_badge(cx);
    let play = diary::play(l, cx);
    let hero = div()
        .px(px(36.))
        .child(name)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .mt(px(8.))
                .child(ui::text(15., LIGHT, ink::STRONG).child(home.played()))
                .children(version),
        )
        .child(div().flex().mt(px(22.)).children(play));

    let days = diary::days(home.worlds, home.shots);
    let mut line = div()
        .id("sky-days")
        .flex()
        .items_start()
        .px(px(36.))
        .overflow_x_scroll();
    if days.is_empty() {
        line = line.child(diary::blank());
    }
    for (n, day) in days.into_iter().take(14).enumerate() {
        let mut inner = div().relative().flex().flex_col().gap(px(4.)).p(px(8.));
        // The day's first picture, else the world's own.
        match (day.shots.first(), day.worlds.first()) {
            (Some(shot), _) => {
                inner = inner.child(diary::photo(
                    l,
                    shot,
                    |d| d.w_full().h(px(150.)).rounded(px(16.)),
                    cx,
                ));
            }
            (None, Some(w)) => {
                inner = inner.child(
                    div()
                        .w_full()
                        .h(px(150.))
                        .rounded(px(16.))
                        .overflow_hidden()
                        .child(l.world_picture(w, 262., 150.)),
                );
            }
            _ => {}
        }
        if day.shots.len() > 1 {
            let high = if day.shots.len() == 2 { 110. } else { 56. };
            let mut more = div().flex().gap(px(6.)).pt(px(2.));
            for shot in day.shots.iter().skip(1).take(3) {
                more = more.child(diary::photo(
                    l,
                    shot,
                    |d| d.flex_1().h(px(high)).rounded(px(12.)),
                    cx,
                ));
            }
            inner = inner.child(more);
        }
        for (k, w) in day.worlds.iter().take(3).enumerate() {
            let group = SharedString::from(format!("sky-world-{n}-{k}"));
            let el = div()
                .id(group.clone())
                .group(group.clone())
                .flex()
                .items_center()
                .gap(px(10.))
                .p(px(6.))
                .rounded(px(14.))
                .hover(|s| s.bg(white(0.08)))
                .child(l.world_picture(w, 40., 40.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(ui::text(15., SEMI, 1.).truncate().child(w.name.clone()))
                        .child(ui::text(13., LIGHT, ink::STRONG).truncate().child(format!(
                            "{} · {}",
                            tr(w.mode),
                            megabytes(w.size)
                        ))),
                )
                .child(
                    ui::icon("play", 16., white(ink::BODY))
                        .mr(px(6.))
                        .group_hover(group, |s| s.text_color(white(1.))),
                );
            inner = inner.child(l.on_world(el, w, cx));
        }
        line = line.child(
            div()
                .flex()
                .flex_col()
                .flex_none()
                .w(px(296.))
                .child(title(18., 1.3).pb(px(8.)).child(diary::day_name(day.date)))
                .child(
                    // The line the days stand on, each at its mark.
                    div()
                        .relative()
                        .h(px(11.))
                        .mb(px(14.))
                        .child(
                            div()
                                .absolute()
                                .top(px(4.5))
                                .left_0()
                                .w_full()
                                .h(px(2.))
                                .bg(white(0.22)),
                        )
                        .child(div().absolute().left_0().size(px(11.)).rounded_full().bg(
                            if n == 0 {
                                accent_text()
                            } else {
                                ui::color(0x9a8fb8)
                            },
                        )),
                )
                .child(crate::glass::plate(24.).w(px(280.)).child(inner)),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(34.))
        .pt(px(32.))
        .pb(px(20.))
        .child(hero)
        .child(line)
}
