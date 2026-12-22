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
            )
            .child(diary::row_end(l, &row, cx));
        list = list.child(diary::on_row(l, el, &row, cx));
    }
    let foot = diary::foot(l, cx);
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
    let head = diary::head(l, cx);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let mut diary = div().flex().flex_col().px(px(28.)).pt(px(34.)).pb(px(24.));
    let days = diary::days(home.worlds, home.shots);
    if days.is_empty() {
        diary = diary.child(diary::blank());
    }
    for (n, day) in days.into_iter().take(12).enumerate() {
        let mut list = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(10.))
            .pb(px(30.));
        for (k, w) in day.worlds.iter().enumerate() {
            let el = div()
                .id(SharedString::from(format!("journal-world-{n}-{k}")))
                .flex()
                .items_center()
                .gap(px(16.))
                .p(px(12.))
                .rounded(px(16.))
                .bg(ui::color(0x14353f))
                .hover(|s| s.bg(ui::color(0x1b424e)))
                .child(l.world_picture(w, 56., 56.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(title(20., 1.3).truncate().child(w.name.clone()))
                        .child(ui::text(14.5, LIGHT, ink::STRONG).truncate().child(format!(
                            "{} · {}",
                            tr(w.mode),
                            megabytes(w.size)
                        ))),
                )
                .child(
                    ui::text(15., SEMI, 1.)
                        .text_color(accent_text())
                        .pr(px(8.))
                        .child(tr("Continue")),
                );
            list = list.child(l.on_world(el, w, cx));
        }
        if !day.shots.is_empty() {
            let one = day.shots.len() == 1;
            let mut row = div().flex().gap(px(10.));
            for shot in day.shots.iter().take(3) {
                row = row.child(diary::photo(
                    l,
                    shot,
                    |d| {
                        d.flex_1()
                            .max_w(px(if one { 440. } else { 360. }))
                            .h(px(if one { 216. } else { 176. }))
                            .rounded(px(14.))
                    },
                    cx,
                ));
            }
            list = list.child(row);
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
