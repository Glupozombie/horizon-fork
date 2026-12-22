//! The Skyline: all four at once. The Journal's days stand side by side on a line, as the Shelf's
//! instances do, over the Dock's sunset; the Workbench's column holds the rest, and what can be
//! pressed takes the instance's colour.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    // In a small window an open row takes its room from the rows, not from all the instances.
    let mut list = div()
        .id("sky-rows")
        .flex()
        .flex_col()
        .min_h_0()
        .overflow_y_scroll();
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
            );
        list = list
            .child(diary::on_row(l, el, &row, cx))
            .children(diary::under(l, &row, 27., cx));
    }
    let (instances_head, instances) = workbench::instances(l, cx);
    let foot = diary::foot(l, 232., cx);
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
                .child(instances.min_h(px(68.)))
                .children(play.map(|play| div().flex().px(px(6.)).pt(px(10.)).child(play)))
                .child(foot.pt(px(8.))),
        );
    let head = diary::head(l);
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

    let days = diary::days(l, home.worlds);
    let mut line = div()
        .id("sky-days")
        .flex()
        .items_start()
        .px(px(36.))
        .overflow_x_scroll();
    if days.is_empty() {
        line = line.child(diary::blank());
    }
    for (n, day) in days.iter().enumerate() {
        let mut inner = div().relative().flex().flex_col().gap(px(4.)).p(px(8.));
        for (k, entry) in day.entries.iter().enumerate() {
            let open = entry.open(l);
            let group = SharedString::from(format!("sky-entry-{n}-{k}"));
            // The day's last is a card, the ones before it rows under it.
            let play = div().flex().w(px(20.)).justify_end().when(open, |d| {
                d.child(
                    ui::icon("play", 17., white(ink::STRONG))
                        .group_hover(group.clone(), |s| s.text_color(white(1.))),
                )
            });
            let words = div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .child(
                    title(if k == 0 { 20. } else { 15.5 }, 1.3)
                        .truncate()
                        .child(entry.name()),
                )
                .child(
                    ui::tabular(ui::text(13., LIGHT, ink::STRONG))
                        .truncate()
                        .child(match k {
                            0 => entry.line(l),
                            _ => entry.state(l).unwrap_or_else(|| entry.kind().into()),
                        }),
                );
            let clock = ui::tabular(ui::text(13., LIGHT, ink::BODY)).child(entry.clock());
            let el = div()
                .id(group.clone())
                .group(group)
                .flex()
                .p(px(8.))
                .rounded(px(16.))
                .when(open, |d| d.hover(|s| s.bg(white(0.08))));
            let el = if k == 0 {
                el.flex_col()
                    .gap(px(12.))
                    .bg(white(0.05))
                    .child(
                        div()
                            .flex()
                            .justify_between()
                            .child(entry.picture(l, 112.))
                            .child(clock.pr(px(4.))),
                    )
                    .child(div().flex().items_center().child(words).child(play))
            } else {
                el.items_center()
                    .gap(px(10.))
                    .child(entry.picture(l, 40.))
                    .child(words)
                    .child(clock)
                    .child(play)
            };
            inner = inner.child(entry.on(l, el, cx));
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
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .size(px(11.))
                                .rounded_full()
                                .bg(if n == 0 { accent_text() } else { white(0.55) }),
                        ),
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
