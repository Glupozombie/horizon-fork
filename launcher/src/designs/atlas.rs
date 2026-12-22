//! The Atlas: a survey map drawn for this window, with a pin for each world, a flag in the water
//! for each server and the instance in the map's title block.
use super::*;

thread_local! {
    static MAP: RefCell<Option<Baked>> = const { RefCell::new(None) };
}

/// Where the sea ends, and how far apart the contours are.
const SHORE: f32 = 0.47;
const CONTOUR: f32 = 0.028;

fn cell(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1)
        ^ (y as u32).wrapping_mul(0x85eb_ca77)
        ^ seed.wrapping_mul(0xc2b2_ae3d);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

fn smooth(x: f32, y: f32, seed: u32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let ease = |f: f32| f * f * f * (f * (f * 6. - 15.) + 10.);
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| cell(i as i32 + a, j as i32 + b, seed);
    let top = at(0, 0) * (1. - u) + at(1, 0) * u;
    let low = at(0, 1) * (1. - u) + at(1, 1) * u;
    top * (1. - v) + low * v
}

/// The land's height at a point of the window, 0 to about 1.
fn height(x: f32, y: f32) -> f32 {
    let (x, y) = (x / 330. + 11.3, y / 330. + 4.7);
    let mut sum = 0.;
    for (n, (scale, weight)) in [(1., 0.56), (2.1, 0.26), (4.3, 0.12), (8.7, 0.06)]
        .into_iter()
        .enumerate()
    {
        sum += smooth(x * scale, y * scale, n as u32 + 21) * weight;
    }
    sum
}

fn map(w: u32, h: u32) -> Vec<[u8; 3]> {
    let (w, h) = (w as usize, h as usize);
    // One row and column more, to see where a contour runs between two pixels.
    let stride = w + 1;
    let mut land = Vec::with_capacity(stride * (h + 1));
    for y in 0..=h {
        for x in 0..=w {
            land.push(height(x as f32, y as f32));
        }
    }
    let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
    let mix = |a: [u8; 3], b: [u8; 3], t: f32| {
        [0, 1, 2].map(|i| (a[i] as f32 * (1. - t) + b[i] as f32 * t) as u8)
    };
    let tints = [
        0xe9ecd0, 0xdfe7c1, 0xd6e0b4, 0xdcdcaa, 0xe3d6a4, 0xe2c99a, 0xdcbb90, 0xe9dcc8,
    ]
    .map(rgb);
    let sea = [0xb9d6dc, 0xaccdd6, 0x9fc3cf].map(rgb);
    let line = rgb(0x8a6a3f);
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let at = |dx: usize, dy: usize| land[(y + dy) * stride + x + dx];
            let e = at(0, 0);
            let band = |e: f32| ((e - SHORE) / CONTOUR).floor() as i32;
            let (b, r, d) = (band(e), band(at(1, 0)), band(at(0, 1)));
            let edge = b != r || b != d;
            let grid = x % 160 == 0 || y % 160 == 0;
            let mut c = if e >= SHORE {
                // Lit from the north-west, as relief is drawn.
                let slope = ((at(1, 0) - e) + (at(0, 1) - e)) * 34.;
                let tint = tints[(b as usize / 2).min(tints.len() - 1)];
                let c = mix(
                    tint,
                    if slope > 0. { [255; 3] } else { rgb(0x5b5a30) },
                    (slope.abs() * 0.5).min(0.34),
                );
                match edge {
                    true if b.max(r).max(d) == 0 => rgb(0x35605f),
                    true => {
                        let main = b.max(r).max(d) % 5 == 0;
                        mix(c, line, if main { 0.72 } else { 0.34 })
                    }
                    false => c,
                }
            } else {
                let c = sea[((-1 - b) as usize / 2).min(2)];
                let shore = b.max(r).max(d) >= 0;
                match edge {
                    true if shore => rgb(0x35605f),
                    // The shore's own lines, fading out to sea.
                    true if b >= -4 => mix(c, rgb(0x4f8693), 0.55 + b as f32 * 0.1),
                    _ => c,
                }
            };
            if grid {
                c = mix(c, rgb(0x27352c), 0.13);
            }
            out.push(c);
        }
    }
    out
}

pub(super) fn ground() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |b, (), window, _| {
            let size = (
                f32::from(b.size.width).max(1.) as u32,
                f32::from(b.size.height).max(1.) as u32,
            );
            let image = baked(&MAP, size, window, map);
            let _ = window.paint_image(b, b, gpui::Corners::default(), image, 0, false);
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// A spot for `name` in a window of `w` by `h`: on land well above the shore, or in open water;
/// always the same one, clear of the title block, the bar and the `taken` spots.
fn spot(name: &str, dry: bool, w: f32, h: f32, taken: &[(f32, f32)]) -> Option<(f32, f32)> {
    let mut seed = name.bytes().fold(0x811c_9dc5u32, |n, b| {
        (n ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32
    };
    (0..900).find_map(|_| {
        let x = 410. + next() * (w - 410. - 190.).max(1.);
        let y = 128. + next() * (h - 128. - 60.).max(1.);
        let e = height(x, y);
        let fits = if dry {
            e > SHORE + 0.03
        } else {
            e < SHORE - 0.02
        };
        let clear = taken
            .iter()
            .all(|(a, b)| (a - x).abs() > 205. || (b - y).abs() > 66.);
        (fits && clear).then_some((x, y))
    })
}

fn paper() -> Div {
    div()
        .bg(ui::color(0xf4f1df))
        .border_1()
        .border_color(ui::color(0x5d6b52))
}

pub(super) fn frame(
    l: &mut Launcher,
    page: AnyElement,
    home: bool,
    window: &Window,
    cx: &mut Context<Launcher>,
) -> Div {
    let mut pages = div().flex().items_center();
    for (page, name, _, lit) in l.pages() {
        let el = div()
            .id(SharedString::from(format!("atlas-{name}")))
            .flex()
            .items_center()
            .h(px(50.))
            .px(px(if l.narrow() { 11. } else { 16. }))
            .border_b_2()
            .border_color(if lit {
                accent()
            } else {
                gpui::transparent_black()
            })
            .child(
                ui::text(15., SEMI, if lit { 1. } else { ink::STRONG })
                    .hover(|s| s.text_color(white(1.)))
                    .child(name),
            );
        pages = pages.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(l.narrow(), 50., true, cx);
    let bar = paper()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(12.))
        .pl(px(6.))
        .pr(px(8.))
        .child(pages)
        .child(div().w(px(1.)).h(px(26.)).bg(white(0.25)))
        .child(tools);
    let bar = div()
        .flex()
        .flex_none()
        .justify_end()
        .px(px(24.))
        .pt(px(20.))
        .pb(px(16.))
        .child(bar);
    if !home || l.home_panel_open {
        return div()
            .flex()
            .flex_col()
            .child(bar)
            .child(l.page_in_panel(page));
    }
    let (w, h) = (
        f32::from(window.viewport_size().width),
        f32::from(window.viewport_size().height),
    );
    // Under a title bar the launcher starts lower than the map does.
    let down = if titlebar::render(&l.theme, window).is_some() {
        32.
    } else {
        0.
    };
    let mut pins = fill_parent();
    let mut taken = Vec::new();
    for (i, world) in l.worlds.list.clone().iter().take(9).enumerate() {
        let Some((x, y)) = spot(&world.folder, true, w, h, &taken) else {
            continue;
        };
        taken.push((x, y));
        let el = div()
            .id(SharedString::from(format!("pin-{i}")))
            .absolute()
            .left(px(x - 25.))
            .top(px(y - 62. - down))
            .flex()
            .flex_col()
            .hover(|s| s.opacity(0.9))
            .child(
                div()
                    .flex()
                    .items_center()
                    .child(
                        div()
                            .flex_none()
                            .p(px(3.))
                            .bg(if i == 0 { accent() } else { white(1.) })
                            .child(l.world_picture(world, 44., 44.)),
                    )
                    .child(
                        paper()
                            .border_color(if i == 0 { accent() } else { white(1.) })
                            .px(px(9.))
                            .py(px(3.))
                            .child(
                                title(16.5, 1.2)
                                    .whitespace_nowrap()
                                    .child(world.name.clone()),
                            )
                            .child(
                                ui::text(12.5, LIGHT, ink::STRONG)
                                    .line_height(px(15.))
                                    .whitespace_nowrap()
                                    .child(glass_home::last_played(world.last_played)),
                            ),
                    ),
            )
            // The pin's needle, down to the spot itself.
            .child(div().ml(px(24.)).w(px(2.)).h(px(12.)).bg(if i == 0 {
                accent()
            } else {
                white(1.)
            }));
        pins = pins.child(l.on_world(el, world, cx));
    }
    for (i, (server, _)) in l.multiplayer.list.clone().iter().take(6).enumerate() {
        let Some((x, y)) = spot(&server.ip, false, w, h, &taken) else {
            continue;
        };
        taken.push((x, y));
        let (tone, state) = l.server_state(server);
        let up = matches!(tone, Tone::Live);
        let blue = ui::color(if up { 0x1d5a6b } else { 0x5b7780 });
        let el = div()
            .id(SharedString::from(format!("flag-{i}")))
            .absolute()
            .left(px(x))
            .top(px(y - 34. - down))
            .flex()
            .gap(px(8.))
            .hover(|s| s.opacity(0.8))
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(px(20.))
                    .h(px(34.))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(px(2.))
                            .h_full()
                            .bg(blue),
                    )
                    .child(
                        div()
                            .absolute()
                            .left(px(2.))
                            .top_0()
                            .w(px(17.))
                            .h(px(12.))
                            .bg(blue),
                    ),
            )
            .child(
                div()
                    .child(
                        title(16.5, 1.1)
                            .italic()
                            .font_weight(LIGHT)
                            .text_color(ui::color(0x123c49))
                            .whitespace_nowrap()
                            .child(server.name.clone()),
                    )
                    .child(
                        ui::text(12.5, MEDIUM, 1.)
                            .line_height(px(15.))
                            .text_color(ui::color(0x123c49))
                            .child(state),
                    ),
            );
        pins = pins.child(l.on_server(el, server, cx));
    }
    div()
        .flex()
        .flex_col()
        .child(page)
        .child(pins)
        .child(div().absolute().top_0().right_0().child(bar))
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let icon = home
        .instance
        .as_ref()
        .map(|i| l.glass_instance_icon(i, 44.));
    let version = l.version_badge(cx);
    let name = l.on_switch(
        div()
            .id("atlas-name")
            .flex()
            .items_center()
            .gap(px(12.))
            .children(icon)
            .child(title(38., 1.1).min_w_0().truncate().child(home.name()))
            .child(ui::icon("arrow-down-01", 18., white(ink::BODY))),
        cx,
    );
    let mut legend = div().flex().flex_col();
    for (tab, count) in &home.tabs {
        let (name, icon) = glass_home_tabs::tab_label(*tab);
        let el = div()
            .id(SharedString::from(format!("legend-{tab:?}")))
            .flex()
            .items_center()
            .gap(px(12.))
            .h(px(36.))
            .px(px(8.))
            .hover(|s| s.bg(white(0.07)))
            .child(ui::icon(icon, 17., accent_text()))
            .child(ui::text(14.5, MEDIUM, 1.).flex_1().child(name))
            .children(
                count
                    .filter(|n| *n > 0)
                    .map(|n| ui::text(14., LIGHT, ink::STRONG).child(n.to_string())),
            );
        legend = legend.child(l.on_tab(el, *tab, cx));
    }
    let played = home.played();
    // The title block, in a surveyor's double frame.
    let block = paper().p(px(4.)).w(px(340.)).child(
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .p(px(18.))
            .border_1()
            .border_color(ui::color(0x5d6b52))
            .child(
                div()
                    .relative()
                    .child(name)
                    .children(l.instance_menu_at(52., false, cx)),
            )
            .child(ui::text(14., LIGHT, ink::STRONG).child(played))
            .child(home.play)
            .child(div().flex().children(version))
            .child(rule(0.35))
            .child(legend),
    );
    div()
        .flex()
        .flex_col()
        .items_start()
        .px(px(24.))
        .pt(px(20.))
        .pb(px(24.))
        .child(block)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Worlds land on land and servers in the water, apart from each other and always at the same
    /// place, in the smallest window and a large one.
    #[test]
    fn pins_keep_to_their_ground() {
        for (w, h) in [(960., 640.), (1280., 800.), (2560., 1440.)] {
            let mut taken = Vec::new();
            for (name, dry) in [("Harbor", true), ("Valley", true), ("a.example", false)] {
                let at = spot(name, dry, w, h, &taken);
                assert_eq!(at, spot(name, dry, w, h, &taken), "{name}: moves");
                let Some((x, y)) = at else { continue };
                assert_eq!(height(x, y) >= SHORE, dry, "{name} at {w}x{h}");
                assert!(x < w && y < h, "{name} at {w}x{h}: outside");
                taken.push((x, y));
            }
            assert!(!taken.is_empty(), "{w}x{h}: nothing on the map");
        }
    }
}
