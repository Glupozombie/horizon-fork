//! The Nightfall: the Journal's days in panes of glass over the Dock's sunset. The instance's name
//! is written on the sky, and the dock stands under it, its keys the parts of the instance.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let width = if l.narrow() { 304. } else { 344. };
    let name = diary::name(l, width - 30., 76., cx);
    let version = l.version_badge(cx);
    let play = diary::play(l, cx);
    let mut keys = div().relative().grid().grid_cols(4).gap(px(2.)).p(px(8.));
    for row in diary::rows(l, cx) {
        // A key has room for one short word.
        let label = match row.name {
            name if name == tr("Resource Packs") => tr("Packs"),
            name => name,
        };
        let a = if row.lit { ink::FULL } else { ink::BODY };
        let el = div()
            .id(SharedString::from(format!("night-{}", row.name)))
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(5.))
            .h(px(64.))
            .rounded(px(16.))
            .when(row.lit, |d| d.bg(white(0.14)))
            .when(!row.lit, |d| d.hover(|s| s.bg(white(0.07))))
            .child(ui::icon(row.icon, 20., white(a)))
            .child(
                ui::text(11., MEDIUM, a)
                    .line_height(px(14.))
                    .max_w_full()
                    .truncate()
                    .child(label),
            )
            .children(row.count.map(|n| {
                div()
                    .absolute()
                    .top(px(6.))
                    .right(px(10.))
                    .child(ui::tabular(ui::text(11., SEMI, ink::BODY)).child(n.to_string()))
            }));
        keys = keys.child(diary::on_row(l, el, &row, cx));
    }
    let foot = diary::foot(l, cx);
    let rail = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(width + 40.))
        .h_full()
        .pl(px(40.))
        .pt(px(40.))
        .pb(px(20.))
        .child(name)
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(12.))
                .mt(px(10.))
                .child(ui::text(14.5, LIGHT, ink::STRONG).child(diary::played(l)))
                .children(version),
        )
        .child(div().flex().mt(px(18.)).children(play))
        .child(crate::glass::plate(24.).mt(px(28.)).child(keys))
        .child(div().flex_1())
        .child(
            div().flex().child(
                crate::glass::plate(20.)
                    .p(px(6.))
                    .child(div().relative().child(foot)),
            ),
        );
    let head = diary::head(l, cx);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let mut panes = div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .px(px(28.))
        .pt(px(40.))
        .pb(px(24.));
    let days = diary::days(l, home.worlds);
    if days.is_empty() {
        panes = panes.child(diary::blank());
    }
    for (n, day) in days.iter().enumerate() {
        let mut inner = div()
            .relative()
            .flex()
            .flex_col()
            .gap(px(4.))
            .p(px(14.))
            .child(
                title(17., 1.3)
                    .px(px(6.))
                    .pb(px(4.))
                    .child(diary::day_name(day.date)),
            );
        for (k, entry) in day.entries.iter().enumerate() {
            let first = (n, k) == (0, 0);
            let open = entry.open(l);
            let group = SharedString::from(format!("night-entry-{n}-{k}"));
            let el = div()
                .id(group.clone())
                .group(group.clone())
                .flex()
                .items_center()
                .gap(px(16.))
                .p(px(6.))
                .pr(px(12.))
                .rounded(px(14.))
                .when(open, |d| d.hover(|s| s.bg(white(0.07))))
                .child(entry.picture(l, if first { 92. } else { 52. }))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(
                            title(if first { 26. } else { 17. }, 1.3)
                                .truncate()
                                .child(entry.name()),
                        )
                        .child(
                            ui::tabular(ui::text(14., LIGHT, ink::STRONG))
                                .truncate()
                                .child(entry.line(l)),
                        ),
                )
                .child(ui::tabular(ui::text(13.5, LIGHT, ink::BODY)).child(entry.clock()))
                .child(div().flex().w(px(24.)).justify_end().when(open, |d| {
                    d.child(
                        ui::icon("play", 19., white(ink::STRONG))
                            .group_hover(group, |s| s.text_color(white(1.))),
                    )
                }));
            inner = inner.child(entry.on(l, el, cx));
        }
        panes = panes.child(crate::glass::plate(22.).child(inner));
    }
    panes
}
