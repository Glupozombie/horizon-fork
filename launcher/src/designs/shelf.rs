//! The Shelf: a console's home screen. The instances stand on one shelf, the chosen one large and
//! showing its last screenshot; the whole room takes its colour.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mark = l.horizon_mark(30.);
    let mut pages = div()
        .flex()
        .items_center()
        .gap(px(2.))
        .p(px(4.))
        .rounded_full()
        .bg(white(0.07));
    for (page, name, _, lit) in l.pages() {
        let el = div()
            .id(SharedString::from(format!("shelf-{name}")))
            .flex()
            .items_center()
            .h(px(36.))
            .px(px(18.))
            .rounded_full()
            .when(lit, |d| d.bg(gpui::white()))
            .when(!lit, |d| d.hover(|s| s.bg(white(0.05))))
            .child(ui::text(14.5, SEMI, if lit { ink::FULL } else { ink::BODY }).child(name));
        pages = pages.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(true, 50., true, cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .h(px(72.))
                .px(px(40.))
                .child(div().flex().flex_1().child(mark))
                .child(pages)
                .child(div().flex().flex_1().justify_end().child(tools)),
        )
        .child(page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let chosen = home.instance.as_ref().map(|i| i.id.clone());
    let side = picture_cache::Look::Fit(l.window_side());
    let cover = (home.shots.first()).and_then(|shot| l.picture(&shot.path, side, cx));
    let mut shelf = div()
        .id("shelf")
        .flex()
        .items_end()
        .gap(px(20.))
        .px(px(64.))
        .py(px(12.))
        .overflow_x_scroll();
    for i in &home.instances {
        let on = chosen.as_ref() == Some(&i.id);
        let colour = ui::color(colour_of(i));
        let (w, h) = if on { (420., 300.) } else { (172., 220.) };
        let icon = l.glass_instance_icon(i, if on { 64. } else { 76. });
        let face = div()
            .relative()
            .w(px(w))
            .h(px(h))
            .rounded(px(26.))
            .overflow_hidden()
            .bg(colour);
        let face = match cover.clone().filter(|_| on) {
            Some(picture) => face
                .child(
                    img(picture)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .rounded(px(26.))
                        .object_fit(ObjectFit::Cover),
                )
                .child(
                    div()
                        .absolute()
                        .left(px(18.))
                        .bottom(px(18.))
                        .p(px(5.))
                        .rounded(px(20.))
                        .bg(gpui::white())
                        .child(icon),
                ),
            // The others' spines: the icon on the instance's colour, a lighter foot under it.
            None => face
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .bottom_0()
                        .w_full()
                        .h(px(66.))
                        .bg(gpui::white().opacity(0.86)),
                )
                .child(
                    fill_parent()
                        .flex()
                        .justify_center()
                        .pt(px(h * 0.18))
                        .child(icon),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .bottom_0()
                        .w_full()
                        .h(px(66.))
                        .flex()
                        .flex_col()
                        .justify_center()
                        .px(px(16.))
                        .child(
                            ui::text(14.5, SEMI, ink::FULL)
                                .truncate()
                                .child(i.name.clone()),
                        )
                        .child(
                            ui::text(12.5, LIGHT, ink::BODY)
                                .truncate()
                                .child(instances::play_time(i.played)),
                        ),
                ),
        };
        let el = div()
            .id(SharedString::from(format!("shelf-{}", i.id)))
            .flex_none()
            .rounded(px(32.))
            .p(px(5.))
            .border_2()
            .border_color(if on {
                accent()
            } else {
                gpui::transparent_black()
            })
            .when(!on, |d| d.hover(|s| s.border_color(white(0.25))))
            .child(face);
        shelf = shelf.child(l.on_instance(el, i, cx));
    }
    let new = l.on_new_instance(
        div()
            .id("shelf-new")
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .w(px(120.))
            .h(px(220.))
            .mb(px(7.))
            .rounded(px(26.))
            .bg(white(0.05))
            .hover(|s| s.bg(white(0.09)))
            .tooltip(ui::tip(tr("New instance")))
            .child(ui::icon("plus-sign", 28., white(ink::QUIET))),
        cx,
    );
    let version = l.version_badge(cx);
    let mut keys = div().flex().justify_center().gap(px(26.));
    for (tab, count) in &home.tabs {
        let (name, icon) = glass_home_tabs::tab_label(*tab);
        let count = count.filter(|n| *n > 0);
        let el = div()
            .id(SharedString::from(format!("shelf-tab-{tab:?}")))
            .group("shelf-key")
            .flex()
            .flex_col()
            .items_center()
            .gap(px(8.))
            .w(px(96.))
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(px(60.))
                    .rounded_full()
                    .bg(gpui::white())
                    .group_hover("shelf-key", |s| s.bg(accent().opacity(0.16)))
                    .child(ui::icon(icon, 24., accent_text()))
                    .children(count.map(|n| {
                        div()
                            .absolute()
                            .top(px(-2.))
                            .right(px(-4.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .min_w(px(22.))
                            .h(px(22.))
                            .px(px(6.))
                            .rounded_full()
                            .bg(accent())
                            .child(
                                ui::text(12., SEMI, 1.)
                                    .text_color(ui::color(ui::look().on_accent))
                                    .child(n.to_string()),
                            )
                    })),
            )
            .child(
                ui::text(13., MEDIUM, ink::STRONG)
                    .whitespace_nowrap()
                    .child(name),
            );
        keys = keys.child(l.on_tab(el, *tab, cx));
    }
    div()
        .flex()
        .flex_col()
        .justify_between()
        .pb(px(26.))
        .child(shelf.child(new))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(32.))
                .px(px(70.))
                .py(px(16.))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .min_w_0()
                        .child(title(46., 1.1).truncate().child(home.name()))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.))
                                .mt(px(4.))
                                .child(ui::text(15., LIGHT, ink::SOFT).child(home.played()))
                                .children(version),
                        ),
                )
                .child(home.play),
        )
        .child(keys)
}
