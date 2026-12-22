//! The Scrapbook: the Journal's days kept as the Shelf would, in a light room of the instance's
//! colour. The column is a card with the newest picture on it, the other instances stand on a
//! shelf over the days, and what was played on a day is stuck in as large cards.
//!
//! At night (`ScrapbookDark`) the cards are glass over the Skyline's sunset, and only the days
//! are beside the column: no picture on it, Play as wide as it is, the other instances under the
//! name.
use super::*;

fn night() -> bool {
    design::current() == Design::ScrapbookDark
}

/// A card: white paper, or a pane of glass at night.
fn card(round: f32, inner: impl IntoElement) -> Div {
    match night() {
        true => crate::glass::plate(round).child(div().relative().size_full().child(inner)),
        false => div().rounded(px(round)).bg(gpui::white()).child(inner),
    }
}

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let width = if l.narrow() { 250. } else { 296. };
    let inner = width - 32.;
    let icon = (l.selected_instance().cloned()).map(|i| l.glass_instance_icon(&i, 48.));
    let side = picture_cache::Look::Fit(l.window_side());
    let shot = l.screenshots.list.first().map(|s| s.path.clone());
    let cover = shot
        .filter(|_| !night())
        .and_then(|path| l.picture(&path, side, cx));
    let beside = if night() { 60. } else { 0. };
    let name = diary::name(l, inner - 30. - beside, 34., cx);
    let play = diary::play(l, cx);
    let mut list = div()
        .id("scrap-rows")
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .gap(px(2.))
        .mt(px(14.));
    for row in diary::rows(l, cx) {
        let el = div()
            .id(SharedString::from(format!("scrap-{}", row.name)))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .h(px(38.))
            .pl(px(4.))
            .pr(px(8.))
            .rounded_full()
            .when(row.lit, |d| d.bg(accent().opacity(0.16)))
            .when(!row.lit, |d| d.hover(|s| s.bg(white(0.05))))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(30.))
                    .rounded_full()
                    .bg(accent().opacity(0.12))
                    .child(ui::icon(row.icon, 16., accent_text())),
            )
            .child(ui::text(14.5, SEMI, 1.).flex_1().truncate().child(row.name));
        list = list
            .child(diary::on_row(l, el, &row, cx))
            .children(diary::under(l, &row, 34., cx));
    }
    let foot = diary::foot(l, inner, cx);
    // The newest picture, as screenshots are shaped, with the icon stuck over its edge; a small
    // window keeps the height for the rows.
    let high = inner * 9. / 16.;
    let small = l.narrow();
    let top = match (night(), small) {
        (true, _) => div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .children(icon)
            .child(name.flex_1().min_w_0()),
        (_, true) => div().flex_none().children(icon).child(name.mt(px(10.))),
        _ => div()
            .flex_none()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .h(px(high))
                    .rounded(px(18.))
                    .bg(accent().opacity(0.35))
                    .child(div().size_full().overflow_hidden().children(cover.map(|c| {
                        img(c)
                            .size_full()
                            .rounded(px(18.))
                            .object_fit(ObjectFit::Cover)
                    })))
                    .children(icon.map(|icon| {
                        div()
                            .absolute()
                            .left(px(12.))
                            .bottom(px(-20.))
                            .p(px(4.))
                            .rounded(px(16.))
                            .bg(gpui::white())
                            .child(icon)
                    })),
            )
            .child(name.mt(px(28.))),
    };
    let rail = div().flex_none().h_full().p(px(16.)).pr_0().child(
        card(
            28.,
            div()
                .flex()
                .flex_col()
                .size_full()
                .p(px(16.))
                .child(top)
                .child(
                    ui::text(13.5, LIGHT, ink::STRONG)
                        .mt(px(if night() { 10. } else { 2. }))
                        .child(diary::played(l)),
                )
                .child(div().flex().mt(px(14.)).children(play))
                .child(list)
                .child(foot.pt(px(8.))),
        )
        .w(px(width))
        .h_full(),
    );
    let head = diary::head(l);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let shelf = (!night()).then(|| instances_shelf(l, &home, cx));
    let mut book = div().flex().flex_col().gap(px(28.)).px(px(28.));
    let days = diary::days(l, home.worlds);
    if days.is_empty() {
        book = book.child(diary::blank());
    }
    for (n, day) in days.iter().enumerate() {
        let mut stuck = div().flex().flex_wrap().gap(px(14.));
        for (k, entry) in day.entries.iter().enumerate() {
            // The last thing played has its button filled.
            let first = (n, k) == (0, 0);
            let open = entry.open(l);
            let resume = div()
                .flex()
                .items_center()
                .h(px(36.))
                .px(px(17.))
                .rounded_full()
                .bg(if first {
                    accent()
                } else {
                    accent().opacity(0.14)
                })
                .child(
                    ui::text(14., SEMI, 1.)
                        .text_color(if first {
                            ui::color(ui::look().on_accent)
                        } else {
                            accent_text()
                        })
                        .child(tr("Resume")),
                );
            let el = div()
                .id(SharedString::from(format!("scrap-entry-{n}-{k}")))
                .flex()
                .flex_col()
                .justify_between()
                .w(px(286.))
                .h(px(196.))
                .p(px(16.))
                .rounded(px(24.))
                .when(open, |d| {
                    let over = match night() {
                        true => white(0.07),
                        false => white(0.04),
                    };
                    d.hover(|s| s.bg(over))
                })
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .child(entry.picture(l, 92.))
                        .when(open, |d| d.child(resume)),
                )
                .child(
                    div()
                        .child(title(21., 1.25).truncate().child(entry.name()))
                        .child(
                            div()
                                .flex()
                                .justify_between()
                                .gap(px(8.))
                                .child(
                                    ui::tabular(ui::text(14., LIGHT, ink::STRONG))
                                        .min_w_0()
                                        .truncate()
                                        .child(entry.line(l)),
                                )
                                .child(
                                    ui::tabular(ui::text(14., LIGHT, ink::BODY))
                                        .flex_none()
                                        .child(entry.clock()),
                                ),
                        ),
                );
            stuck = stuck.child(card(24., entry.on(l, el, cx)));
        }
        book = book.child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(title(28., 1.2).child(diary::day_name(day.date)))
                .child(stuck),
        );
    }
    div()
        .flex()
        .flex_col()
        .gap(px(24.))
        .pt(px(18.))
        .pb(px(28.))
        .children(shelf)
        .child(book)
}

/// The instances, the chosen one ringed, and a new one at their end.
fn instances_shelf(l: &mut Launcher, home: &Home, cx: &mut Context<Launcher>) -> Stateful<Div> {
    let chosen = home.instance.as_ref().map(|i| i.id.clone());
    let mut shelf = div()
        .id("scrap-shelf")
        .flex()
        .gap(px(10.))
        .px(px(28.))
        .overflow_x_scroll();
    for i in &home.instances {
        let on = chosen.as_ref() == Some(&i.id);
        let icon = l.glass_instance_icon(i, 40.);
        let el = div()
            .id(SharedString::from(format!("scrap-{}", i.id)))
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .p(px(6.))
            .pr(px(18.))
            .rounded(px(22.))
            .bg(gpui::white().opacity(if on { 1. } else { 0.55 }))
            .border_2()
            .border_color(if on {
                accent()
            } else {
                gpui::transparent_black()
            })
            .hover(|s| s.bg(gpui::white()))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(56.))
                    .rounded(px(16.))
                    .bg(ui::color(colour_of(i)))
                    .child(icon),
            )
            .child(
                div()
                    .child(
                        ui::text(14.5, SEMI, 1.)
                            .whitespace_nowrap()
                            .child(i.name.clone()),
                    )
                    .child(
                        ui::text(12.5, LIGHT, ink::STRONG).child(instances::play_time(i.played)),
                    ),
            );
        shelf = shelf.child(l.on_instance(el, i, cx));
    }
    let new = l.on_new_instance(
        div()
            .id("scrap-new")
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .w(px(72.))
            .rounded(px(22.))
            .bg(gpui::white().opacity(0.4))
            .hover(|s| s.bg(gpui::white()))
            .tooltip(ui::tip(tr("New instance")))
            .child(ui::icon("plus-sign", 22., white(ink::BODY))),
        cx,
    );
    shelf.child(new)
}
