//! The Hotbar: an inventory window on a stone wall. The pages are its tabs, worlds and servers lie
//! in its slots, and the instances are the hotbar under it, with the hours played as experience.
use super::*;

const LIP: f32 = 3.;

thread_local! {
    static WALL: RefCell<Option<Baked>> = const { RefCell::new(None) };
}

/// A wall of stone bricks, 16 texels to a tile, drawn here.
pub(super) fn ground() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |b, (), window, _| {
            let size = (
                f32::from(b.size.width).max(1.) as u32,
                f32::from(b.size.height).max(1.) as u32,
            );
            let image = baked(&WALL, size, window, wall);
            let _ = window.paint_image(b, b, gpui::Corners::default(), image, 0, false);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn wall(w: u32, h: u32) -> Vec<[u8; 3]> {
    const TEXEL: u32 = 4;
    let mut out = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let (tx, ty) = (x / TEXEL, y / TEXEL);
            let course = ty / 8;
            // Every other course is shifted by half a brick.
            let bx = tx + if course % 2 == 0 { 0 } else { 8 };
            let (u, v) = (bx % 16, ty % 8);
            let brick = grain(bx / 16, course, 7);
            let mut l = 0.21 + 0.05 * brick + 0.045 * grain(tx, ty, 1);
            if u == 0 || v == 0 {
                l = 0.11 + 0.02 * grain(tx, ty, 2);
            } else if u == 1 || v == 1 {
                l += 0.05;
            } else if u == 15 || v == 7 {
                l -= 0.04;
            }
            // Lit from above.
            l *= 1.12 - 0.55 * y as f32 / h as f32;
            let c = |k: f32| (l * k * 255.).clamp(0., 255.) as u8;
            out.push([c(0.98), c(1.0), c(1.06)]);
        }
    }
    out
}

/// A fixed random number, 0 to 1, for a cell.
fn grain(x: u32, y: u32, seed: u32) -> f32 {
    let mut n =
        x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ seed.wrapping_mul(0xc2b2_ae3d);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// `el` (relative) with a lit and a shaded edge: standing out of the page, or sunk into it.
fn bevel(el: Div, out: bool) -> Div {
    let (light, dark) = (gpui::white().opacity(0.9), ui::color(0x4f4f55));
    let (a, b) = if out { (light, dark) } else { (dark, light) };
    let edge = || div().absolute();
    el.child(edge().bottom_0().left_0().w_full().h(px(LIP)).bg(b))
        .child(edge().top_0().right_0().w(px(LIP)).h_full().bg(b))
        .child(edge().top_0().left_0().w_full().h(px(LIP)).bg(a))
        .child(edge().top_0().left_0().w(px(LIP)).h_full().bg(a))
}

fn panel() -> Div {
    bevel(div().relative().bg(ui::color(0xc6c6c6)), true)
}

fn slot(size: f32) -> Div {
    bevel(
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size))
            .bg(ui::color(0x8b8b8b)),
        false,
    )
}

/// Pixel text, 0 to 1 of the ink.
fn pixel(size: f32, a: f32) -> Div {
    ui::text(size, MEDIUM, a)
        .font_family(crate::design::display())
        .line_height(px((size * 1.25).round()))
}

pub(super) fn frame(
    l: &mut Launcher,
    page: AnyElement,
    home: bool,
    cx: &mut Context<Launcher>,
) -> Div {
    let _ = home;
    let mut tabs = div().flex().items_end().gap(px(4.));
    for (page, name, icon, lit) in l.pages() {
        let el = panel()
            .id(SharedString::from(format!("hot-{name}")))
            .when(!lit, |d| {
                d.bg(ui::color(0x9a9a9f))
                    .hover(|s| s.bg(ui::color(0xb0b0b4)))
            })
            .h(px(if lit { 48. } else { 42. }))
            // The open tab runs into the window under it.
            .when(lit, |d| d.mb(px(-LIP)).pb(px(LIP)))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(18.))
            .child(ui::icon(icon, 19., white(1.)).relative())
            .child(pixel(18., 1.).relative().child(name));
        tabs = tabs.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(true, 46., true, cx);

    // The hotbar: nine slots of instances, and the next free one makes another.
    let chosen = l.selected_instance().cloned();
    let list: Vec<Instance> = (l.instances.list.iter())
        .filter(|i| matches!(i.kind, InstanceKind::Default | InstanceKind::Own))
        .take(8)
        .cloned()
        .collect();
    let mut bar = div()
        .flex()
        .p(px(3.))
        .bg(gpui::black().opacity(0.55))
        .border_2()
        .border_color(gpui::black());
    for n in 0..9 {
        let on = list.get(n).map(|i| &i.id) == chosen.as_ref().map(|i| &i.id) && n < list.len();
        let cell = div()
            .id(("hotbar", n))
            .relative()
            .flex()
            .items_center()
            .justify_center()
            .size(px(58.))
            .border_2()
            .border_color(gpui::white().opacity(0.22))
            .hover(|s| s.bg(gpui::white().opacity(0.14)));
        bar = bar.child(match list.get(n) {
            Some(i) => {
                let icon = l.glass_instance_icon(i, 38.);
                l.on_instance(
                    cell.child(icon)
                        .tooltip(ui::tip(i.name.clone()))
                        .when(on, |d| {
                            d.child(
                                div()
                                    .absolute()
                                    .top(px(-7.))
                                    .left(px(-7.))
                                    .size(px(68.))
                                    .border_4()
                                    .border_color(gpui::white()),
                            )
                        }),
                    i,
                    cx,
                )
            }
            None if n == list.len() => l.on_new_instance(
                cell.tooltip(ui::tip(tr("New instance"))).child(ui::icon(
                    "plus-sign",
                    20.,
                    gpui::white().opacity(0.6),
                )),
                cx,
            ),
            None => cell,
        });
    }
    let minutes = chosen.as_ref().map_or(0, |i| i.played.as_secs() / 60);
    let level = div()
        .flex()
        .flex_col()
        .items_center()
        .children(chosen.map(|i| {
            ui::text(14., BOLD, 1.)
                .text_color(ui::color(0x9dff4f))
                .child(format!("{} · {}", i.name, instances::play_time(i.played)))
        }));
    let experience = div()
        .relative()
        .w_full()
        .h(px(9.))
        .my(px(6.))
        .bg(gpui::black().opacity(0.7))
        .border_1()
        .border_color(gpui::black())
        .child(
            div()
                .h_full()
                .w(relative((minutes % 60) as f32 / 60.))
                .bg(ui::color(0x7ee33a)),
        );
    div()
        .flex()
        .flex_col()
        .px(px(36.))
        .pt(px(16.))
        .child(
            div()
                .flex()
                .flex_none()
                .items_end()
                .justify_between()
                .child(tabs)
                .child(
                    panel()
                        .mb(px(8.))
                        .px(px(6.))
                        .py(px(3.))
                        .child(div().relative().child(tools)),
                ),
        )
        .child(
            panel()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .p(px(LIP))
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_h_0()
                        .child(page),
                ),
        )
        .child(
            div().flex().flex_none().justify_center().py(px(14.)).child(
                div()
                    .flex()
                    .flex_col()
                    .child(level)
                    .child(experience)
                    .child(bar),
            ),
        )
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let version = l.version_badge(cx);
    let side = picture_cache::Look::Fit(l.window_side());
    let cover = (home.shots.first()).and_then(|s| l.picture(&s.path, side, cx));
    let left = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(372.))
        .child(
            bevel(
                div()
                    .relative()
                    .w_full()
                    .h(px(if l.narrow() { 150. } else { 248. }))
                    .bg(gpui::black())
                    .p(px(LIP)),
                false,
            )
            .children(cover.map(|c| {
                div().relative().size_full().overflow_hidden().child(
                    img(c)
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .object_fit(ObjectFit::Cover),
                )
            })),
        )
        .child(pixel(38., 1.).mt(px(12.)).truncate().child(home.name()))
        .child(
            ui::text(13.5, LIGHT, 0.85)
                .mt(px(4.))
                .truncate()
                .child(home.played()),
        )
        .child(div().flex().mt(px(14.)).child(home.play))
        .child(div().flex().mt(px(10.)).children(version));

    let mut worlds = div().grid().grid_cols(2).gap_x(px(16.)).gap_y(px(4.));
    for (i, w) in home.worlds.iter().take(6).enumerate() {
        let el = div()
            .id(SharedString::from(format!("slot-world-{i}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .pr(px(8.))
            .hover(|s| s.bg(gpui::white().opacity(0.45)))
            .child(slot(56.).child(l.world_picture(w, 42., 42.)))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(ui::text(15., SEMI, 1.).truncate().child(w.name.clone()))
                    .child(ui::text(12.5, LIGHT, 0.85).truncate().child(facts(w))),
            );
        worlds = worlds.child(l.on_world(el, w, cx));
    }
    let mut servers = div().grid().grid_cols(2).gap_x(px(16.)).gap_y(px(4.));
    for (i, (s, icon)) in home.servers.iter().take(4).enumerate() {
        let (tone, state) = l.server_state(s);
        let up = matches!(tone, Tone::Live);
        // The server list's bars.
        let bars = div()
            .flex()
            .items_end()
            .gap(px(3.))
            .children((1..=5).map(|n| {
                div().w(px(4.)).h(px(n as f32 * 5.)).bg(ui::color(if up {
                    0x1f7a1a
                } else {
                    0x5a5a5e
                }))
            }));
        let el = div()
            .id(SharedString::from(format!("slot-server-{i}")))
            .flex()
            .items_center()
            .gap(px(10.))
            .pr(px(8.))
            .hover(|s| s.bg(gpui::white().opacity(0.45)))
            .child(slot(56.).child(match icon {
                Some(icon) => img(icon.clone()).size(px(42.)).into_any_element(),
                None => bars.relative().into_any_element(),
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_w_0()
                    .child(ui::text(15., SEMI, 1.).truncate().child(s.name.clone()))
                    .child(ui::text(12.5, LIGHT, 0.85).truncate().child(state)),
            );
        servers = servers.child(l.on_server(el, s, cx));
    }
    let mut holds = div().flex().gap(px(6.));
    for (tab, count) in &home.tabs {
        let (name, icon) = glass_home_tabs::tab_label(*tab);
        let el = div()
            .id(SharedString::from(format!("slot-tab-{tab:?}")))
            .hover(|s| s.bg(gpui::white().opacity(0.45)))
            .tooltip(ui::tip(name))
            .child(
                slot(56.)
                    .child(ui::icon(icon, 26., white(1.)).relative())
                    .children(count.filter(|n| *n > 0).map(|n| {
                        div().absolute().right(px(6.)).bottom(px(2.)).child(
                            ui::text(14., BOLD, 1.)
                                .text_color(gpui::white())
                                .child(n.to_string()),
                        )
                    })),
            );
        holds = holds.child(l.on_tab(el, *tab, cx));
    }
    let head = |s: &'static str| pixel(20., 0.95).pb(px(6.)).child(s);
    div()
        .flex()
        .gap(px(32.))
        .px(px(28.))
        .py(px(22.))
        .child(left)
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .justify_between()
                .child(div().child(head(tr("Worlds"))).child(worlds))
                .child(div().child(head(tr("Servers"))).child(servers))
                .child(holds),
        )
}
