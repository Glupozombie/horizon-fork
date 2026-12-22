//! The Dock: the player's own sky from edge to edge, the instance's name written large on it, and
//! one bar at the window's foot that holds everything else: the pages, the instance, the tools.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mut pages = div().flex().items_center().gap(px(2.));
    for (page, name, icon, lit) in l.pages() {
        let id = SharedString::from(format!("dock-{name}"));
        let el = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(3.))
            .w(px(76.))
            .h(px(56.))
            .rounded(px(16.))
            .when(lit, |d| d.bg(white(0.13)))
            .when(!lit, |d| d.hover(|s| s.bg(white(0.06))))
            .child(ui::icon(
                icon,
                20.,
                white(if lit { ink::FULL } else { ink::BODY }),
            ))
            .child(
                ui::text(12., MEDIUM, if lit { ink::FULL } else { ink::BODY })
                    .line_height(px(15.))
                    .child(name),
            );
        pages = pages.child(l.on_page(el, page, cx));
    }
    let part = || div().flex_none().w(px(1.)).h(px(32.)).bg(white(0.12));
    let instance = l.selected_instance().cloned().map(|i| {
        let icon = l.glass_instance_icon(&i, 36.);
        let el = div()
            .id("dock-instance")
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(56.))
            .px(px(10.))
            .rounded(px(16.))
            .hover(|s| s.bg(white(0.06)))
            .child(icon)
            .child(
                ui::text(15., SEMI, ink::FULL)
                    .max_w(px(170.))
                    .truncate()
                    .child(i.name.clone()),
            )
            .child(ui::icon("more-vertical", 16., white(ink::QUIET)));
        div()
            .relative()
            .child(l.on_switch(el, cx))
            .children(l.instance_menu_at(-72., false, cx))
    });
    let tools = l.tools(true, -60., true, cx);
    div().flex().flex_col().child(page).child(
        div()
            .flex()
            .flex_none()
            .justify_center()
            .pt(px(8.))
            .pb(px(20.))
            .child(
                crate::glass::plate(24.)
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .p(px(10.))
                    .child(div().relative().child(pages))
                    .child(part())
                    .children(instance)
                    .child(part())
                    .child(div().relative().child(tools)),
            ),
    )
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let version = l.version_badge(cx);
    let mut recent = div().flex().flex_col().gap(px(8.)).w(px(332.));
    for (i, w) in home.worlds.iter().take(3).enumerate() {
        let el = crate::glass::plate(18.)
            .id(SharedString::from(format!("dock-world-{i}")))
            .group("dock-world")
            .child(
                div()
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(14.))
                    .p(px(10.))
                    .child(l.world_picture(w, 52., 52.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                ui::text(15., SEMI, ink::FULL)
                                    .truncate()
                                    .child(w.name.clone()),
                            )
                            .child(ui::text(13., LIGHT, ink::BODY).truncate().child(facts(w))),
                    )
                    .child(
                        ui::icon("play", 18., white(ink::OFF))
                            .mr(px(8.))
                            .group_hover("dock-world", |s| s.text_color(white(ink::FULL))),
                    ),
            );
        recent = recent.child(l.on_world(el, w, cx));
    }
    let mut holds = div().flex().flex_wrap().gap_x(px(20.)).gap_y(px(4.));
    for (tab, count) in &home.tabs {
        let (name, _) = glass_home_tabs::tab_label(*tab);
        let el = div()
            .id(SharedString::from(format!("dock-tab-{tab:?}")))
            .flex()
            .gap(px(6.))
            .child(
                ui::text(14., MEDIUM, ink::STRONG)
                    .hover(|s| s.text_color(white(ink::FULL)))
                    .child(name),
            )
            .children(
                count
                    .filter(|n| *n > 0)
                    .map(|n| ui::text(14., LIGHT, ink::NOTE).child(n.to_string())),
            );
        holds = holds.child(l.on_tab(el, *tab, cx));
    }
    div().flex().flex_col().px(px(56.)).pt(px(44.)).child(
        div()
            .flex()
            .items_start()
            .justify_between()
            .gap(px(40.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w_0()
                    .child(title(104., 0.98).line_clamp(2).child(home.name()))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(14.))
                            .mt(px(14.))
                            .child(ui::text(15., LIGHT, ink::STRONG).child(home.played()))
                            .children(version),
                    )
                    .child(div().flex().mt(px(30.)).child(home.play))
                    .child(div().mt(px(26.)).child(holds)),
            )
            .child(recent),
    )
}
