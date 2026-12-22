//! The Journal: a diary of the instance. The days run down the page, each with the worlds left
//! off on it and the screenshots taken; the instance, Play and everything it holds stay beside
//! them (`diary.rs`).
use super::*;

pub(super) fn ground() -> impl IntoElement {
    fill_parent().bg(gpui::linear_gradient(
        200.,
        gpui::linear_color_stop(ui::color(0x0d2830), 0.35),
        gpui::linear_color_stop(ui::color(0x174850), 1.),
    ))
}

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let width = if l.narrow() { 232. } else { 292. };
    let icon = (l.selected_instance().filter(|_| !l.narrow()).cloned())
        .map(|i| l.glass_instance_icon(&i, 52.));
    let name = diary::name(l, width - 40., 52., cx);
    let version = l.version_badge(cx);
    let play = diary::play(l, cx);
    let mut list = div()
        .id("journal-rows")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .mt(px(20.))
        .mx(px(-10.));
    for row in diary::rows(l, cx) {
        let el = div()
            .id(SharedString::from(format!("journal-{}", row.name)))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .h(px(38.))
            .px(px(10.))
            .rounded(px(10.))
            .when(row.lit, |d| d.bg(white(0.10)))
            .when(!row.lit, |d| d.hover(|s| s.bg(white(0.06))))
            .child(ui::icon(row.icon, 18., accent_text()))
            .child(
                ui::text(15.5, MEDIUM, 1.)
                    .flex_1()
                    .truncate()
                    .child(row.name),
            );
        list = list
            .child(diary::on_row(l, el, &row, cx))
            .children(diary::under(l, &row, 30., cx));
    }
    let foot = diary::foot(l, width + 10., cx);
    let rail = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width + 40.))
        .h_full()
        .pl(px(40.))
        .pt(px(32.))
        .pb(px(18.))
        .children(icon)
        .child(name.mt(px(if l.narrow() { 0. } else { 14. })))
        .child(
            ui::text(14.5, LIGHT, ink::STRONG)
                .mt(px(8.))
                .child(diary::played(l)),
        )
        .child(div().flex().children(version))
        .child(div().flex().mt(px(12.)).children(play))
        .child(list)
        .child(foot.pt(px(10.)).ml(px(-10.)));
    let head = diary::head(l);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let mut diary = div().flex().flex_col().px(px(28.)).pt(px(34.)).pb(px(24.));
    let days = diary::days(l, home.worlds);
    if days.is_empty() {
        diary = diary.child(diary::blank());
    }
    for (n, day) in days.iter().enumerate() {
        let mut list = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(10.))
            .pb(px(30.));
        for (k, entry) in day.entries.iter().enumerate() {
            // The last thing played is the likeliest to go on with: its button is filled,
            // and it is larger where there is room.
            let first = (n, k) == (0, 0) && !l.narrow();
            let filled = (n, k) == (0, 0);
            let open = entry.open(l);
            let resume = div()
                .flex()
                .flex_none()
                .items_center()
                .h(px(if first { 46. } else { 38. }))
                .px(px(if first { 24. } else { 18. }))
                .rounded_full()
                .bg(if filled {
                    accent()
                } else {
                    accent().opacity(0.12)
                })
                .child(
                    ui::text(if first { 16. } else { 14.5 }, SEMI, 1.)
                        .text_color(if filled {
                            ui::color(ui::look().on_accent)
                        } else {
                            accent_text()
                        })
                        .child(tr("Resume")),
                );
            let el = div()
                .id(SharedString::from(format!("journal-entry-{n}-{k}")))
                .flex()
                .items_center()
                .gap(px(if first { 20. } else { 16. }))
                .p(px(if first { 16. } else { 12. }))
                .pr(px(20.))
                .rounded(px(16.))
                .bg(ui::color(0x14353f))
                .when(open, |d| d.hover(|s| s.bg(ui::color(0x1b424e))))
                .child(entry.picture(l, if first { 104. } else { 56. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            title(if first { 30. } else { 20. }, 1.3)
                                .truncate()
                                .child(entry.name()),
                        )
                        .child(
                            ui::tabular(ui::text(14.5, LIGHT, ink::STRONG))
                                .truncate()
                                .child(entry.line(l)),
                        ),
                )
                .child(ui::tabular(ui::text(14., LIGHT, ink::BODY)).child(entry.clock()))
                .when(open, |d| d.child(resume));
            list = list.child(entry.on(l, el, cx));
        }
        diary = diary.child(
            div()
                .flex()
                .gap(px(20.))
                .child(
                    title(18., 1.3)
                        .flex_none()
                        .w(px(96.))
                        .pt(px(2.))
                        .text_right()
                        .child(diary::day_name(day.date)),
                )
                .child(
                    // The thread the days hang on.
                    div()
                        .relative()
                        .flex_none()
                        .w(px(11.))
                        .child(
                            div()
                                .absolute()
                                .left(px(4.5))
                                .top(px(9.))
                                .bottom(px(-9.))
                                .w(px(2.))
                                .bg(white(0.16)),
                        )
                        .child(
                            div()
                                .absolute()
                                .top(px(8.))
                                .size(px(11.))
                                .rounded_full()
                                .bg(if n == 0 {
                                    accent()
                                } else {
                                    ui::color(0x4f7780)
                                }),
                        ),
                )
                .child(list),
        );
    }
    diary
}
