//! The Journal: a diary of the instance. The days run down the page, each with the worlds left
//! off on it, the screenshots taken; Play stays beside them.
use super::*;
use chrono::NaiveDate;

pub(super) fn ground() -> impl IntoElement {
    fill_parent().bg(gpui::linear_gradient(
        200.,
        gpui::linear_color_stop(ui::color(0x0d2830), 0.35),
        gpui::linear_color_stop(ui::color(0x174850), 1.),
    ))
}

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mark = l.horizon_mark(28.);
    let mut pages = div().flex().items_center().gap(px(24.));
    for (page, name, _, lit) in l.pages() {
        let el = div()
            .id(SharedString::from(format!("journal-{name}")))
            .flex()
            .items_center()
            .gap(px(8.))
            .when(lit, |d| {
                d.child(div().size(px(7.)).rounded_full().bg(accent()))
            })
            .child(
                ui::text(16., SEMI, if lit { 1. } else { ink::BODY })
                    .hover(|s| s.text_color(white(1.)))
                    .child(name),
            );
        pages = pages.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(false, 50., true, cx);
    div()
        .flex()
        .flex_col()
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(28.))
                .h(px(72.))
                .px(px(48.))
                .child(mark)
                .child(pages)
                .child(div().flex_1())
                .child(tools),
        )
        .child(page)
}

enum Entry {
    World(World),
    /// Screenshots by their place in the list.
    Shots(Vec<(usize, Shot)>),
}

fn day_of(t: std::time::SystemTime) -> NaiveDate {
    chrono::DateTime::<chrono::Local>::from(t).date_naive()
}

fn day_name(day: NaiveDate) -> String {
    match (chrono::Local::now().date_naive() - day).num_days() {
        0 => tr("Today").into(),
        1 => tr("Yesterday").into(),
        2..=6 => day.format("%A").to_string(),
        _ => day.format("%-d %B").to_string(),
    }
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let icon = home
        .instance
        .as_ref()
        .map(|i| l.glass_instance_icon(i, 64.));
    let name = l.on_switch(
        div()
            .id("journal-name")
            .flex()
            .items_center()
            .gap(px(10.))
            .child(title(60., 1.02).line_clamp(3).child(home.name()))
            .child(ui::icon("arrow-down-01", 24., white(ink::QUIET))),
        cx,
    );
    let version = l.version_badge(cx);
    let mut holds = div().flex().flex_col();
    for (tab, count) in &home.tabs {
        let (name, icon) = glass_home_tabs::tab_label(*tab);
        let el = div()
            .id(SharedString::from(format!("journal-tab-{tab:?}")))
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(38.))
            .px(px(10.))
            .mx(px(-10.))
            .rounded(px(10.))
            .hover(|s| s.bg(white(0.07)))
            .child(ui::icon(icon, 18., accent_text()))
            .child(ui::text(15.5, MEDIUM, 1.).flex_1().child(name))
            .children(
                count
                    .filter(|n| *n > 0)
                    .map(|n| ui::text(15., LIGHT, ink::BODY).child(n.to_string())),
            );
        holds = holds.child(l.on_tab(el, *tab, cx));
    }
    let played = home.played();
    let left = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(if l.narrow() { 290. } else { 360. }))
        .children(icon)
        .child(
            div()
                .relative()
                .mt(px(16.))
                .child(name)
                .children(l.instance_menu_at(76., false, cx)),
        )
        .child(ui::text(15.5, LIGHT, ink::STRONG).mt(px(8.)).child(played))
        .child(div().flex().mt(px(14.)).children(version))
        .child(div().flex().mt(px(24.)).child(home.play))
        .child(div().mt(px(28.)).child(holds));

    // What happened, by day.
    let mut days: std::collections::BTreeMap<NaiveDate, Vec<Entry>> = Default::default();
    for w in home.worlds {
        days.entry(day_of(w.last_played))
            .or_default()
            .push(Entry::World(w));
    }
    let mut shots: std::collections::BTreeMap<NaiveDate, Vec<(usize, Shot)>> = Default::default();
    for (i, s) in home.shots.into_iter().enumerate() {
        shots.entry(day_of(s.taken)).or_default().push((i, s));
    }
    for (day, taken) in shots {
        days.entry(day).or_default().push(Entry::Shots(taken));
    }
    let mut diary = div().flex().flex_col().flex_1().min_w_0();
    for (n, (day, entries)) in days.into_iter().rev().take(12).enumerate() {
        let mut list = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(10.))
            .pb(px(30.));
        for (k, entry) in entries.into_iter().enumerate() {
            let id = SharedString::from(format!("journal-{n}-{k}"));
            list = list.child(match entry {
                Entry::World(w) => {
                    let el =
                        div()
                            .id(id)
                            .group("journal-row")
                            .flex()
                            .items_center()
                            .gap(px(16.))
                            .p(px(12.))
                            .rounded(px(16.))
                            .bg(ui::color(0x14353f))
                            .hover(|s| s.bg(ui::color(0x1b424e)))
                            .child(l.world_picture(&w, 56., 56.))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_w_0()
                                    .child(title(20., 1.3).truncate().child(w.name.clone()))
                                    .child(
                                        ui::text(14.5, LIGHT, ink::STRONG).truncate().child(
                                            format!("{} · {}", tr(w.mode), megabytes(w.size)),
                                        ),
                                    ),
                            )
                            .child(
                                ui::text(15., SEMI, 1.)
                                    .text_color(accent_text())
                                    .pr(px(8.))
                                    .child(tr("Continue")),
                            );
                    l.on_world(el, &w, cx).into_any_element()
                }
                Entry::Shots(taken) => {
                    let few = taken.len().min(3);
                    let mut row = div().flex().gap(px(10.));
                    for (i, shot) in taken.into_iter().take(3) {
                        let picture = l.shot_picture(&shot.path, cx);
                        row = row.child(
                            l.on_shot(
                                div()
                                    .id(SharedString::from(format!("journal-shot-{i}")))
                                    .flex_1()
                                    .max_w(px(if few == 1 { 420. } else { 330. }))
                                    .h(px(if few == 1 { 200. } else { 168. }))
                                    .rounded(px(14.))
                                    .overflow_hidden()
                                    .hover(|s| s.opacity(0.88))
                                    .child(picture),
                                i,
                                cx,
                            ),
                        );
                    }
                    row.into_any_element()
                }
            });
        }
        diary = diary.child(
            div()
                .relative()
                .flex()
                .gap(px(24.))
                .child(
                    div()
                        .flex_none()
                        .w(px(104.))
                        .pt(px(2.))
                        .child(title(18., 1.3).text_right().child(day_name(day))),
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
    div()
        .flex()
        .gap(px(if l.narrow() { 12. } else { 40. }))
        .px(px(48.))
        .pt(px(24.))
        .pb(px(24.))
        .child(left)
        .child(diary)
}
