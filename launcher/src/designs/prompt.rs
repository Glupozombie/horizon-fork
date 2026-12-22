//! The Prompt: an amber terminal. Every line that does something shows the key that does it, and
//! the keys work whenever no field is being typed in. The sun coming up is drawn in characters.
use super::*;

/// The screen's scan lines.
pub(super) fn ground() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |b, (), window, _| {
            let shade = gpui::black().opacity(0.20);
            let mut y = b.top();
            while y < b.bottom() {
                window.paint_quad(gpui::fill(
                    Bounds::new(point(b.left(), y), gpui::size(b.size.width, px(1.))),
                    shade,
                ));
                y += px(3.);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn line(size: f32, a: f32) -> Div {
    div()
        .font_family(theme::MONO)
        .text_size(px(size))
        .line_height(px((size * 1.6).round()))
        .text_color(white(a))
        .whitespace_nowrap()
}

/// The key a line answers to.
fn cap(key: impl Into<SharedString>) -> Div {
    line(14., 1.)
        .flex_none()
        .w(px(34.))
        .text_color(accent_text())
        .child(format!("[{}]", key.into()))
}

/// What the pages and the lines of Home answer to.
pub(super) fn key(l: &mut Launcher, key: &str, cx: &mut Context<Launcher>) -> bool {
    let page = match key {
        "h" => Some(Page::Play),
        "b" => Some(Page::Mods),
        "s" => Some(Page::Servers),
        "w" if l.wardrobe_shown() => Some(Page::Wardrobe),
        "," => Some(Page::Settings),
        _ => None,
    };
    if let Some(page) = page {
        l.go(page);
        l.home_panel_open = false;
        return true;
    }
    if l.page != Page::Play {
        return false;
    }
    match key {
        "p" if l.can_start_selected() => l.play(),
        "[" | "]" => {
            let list: Vec<Instance> = (l.instances.list.iter())
                .filter(|i| matches!(i.kind, InstanceKind::Default | InstanceKind::Own))
                .cloned()
                .collect();
            let now = l.selected_instance().map(|i| i.id.clone());
            let at = list.iter().position(|i| Some(&i.id) == now.as_ref());
            let Some(at) = at else { return false };
            let step = if key == "]" { 1 } else { list.len() - 1 };
            l.select_instance(&list[(at + step) % list.len()]);
        }
        n => {
            let Some(i) = n.parse::<usize>().ok().filter(|n| *n > 0) else {
                return false;
            };
            let Some(w) = l.worlds.list.get(i - 1).cloned() else {
                return false;
            };
            if !l.can_start_selected() {
                return false;
            }
            l.quick_play("--world", w.folder);
        }
    }
    cx.notify();
    true
}

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let mut bar = div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(44.))
        .px(px(14.))
        .gap(px(4.))
        .bg(ui::color(0x26190b))
        .border_t_1()
        .border_color(white(0.35));
    for (page, name, _, lit) in l.pages() {
        let key = match page {
            Page::Play => "h",
            Page::Mods => "b",
            Page::Servers => "s",
            _ => "w",
        };
        let el = div()
            .id(SharedString::from(format!("bar-{name}")))
            .px(px(10.))
            .h(px(28.))
            .flex()
            .items_center()
            .when(lit, |d| d.bg(white(1.)))
            .when(!lit, |d| d.hover(|s| s.bg(white(0.12))))
            .child(
                line(14., 1.)
                    .when(lit, |d| d.text_color(ui::on_paper()))
                    .child(format!("{key}:{}", name.to_lowercase())),
            );
        bar = bar.child(l.on_page(el, page, cx));
    }
    let tools = l.tools(false, -48., true, cx);
    div()
        .flex()
        .flex_col()
        .child(page)
        .child(bar.child(div().flex_1()).child(tools))
}

/// Horizon's mark in characters: the sun over the water, cut by the evening's bands.
fn sun() -> Div {
    let (w, h) = (46i32, 23i32);
    let mut art = div().flex().flex_col();
    for y in 0..h {
        let mut s = String::new();
        for x in 0..w {
            let dx = (x as f32 - 22.5) / 16.;
            let dy = (y as f32 - 14.) / 8.6;
            let inside = dx * dx + dy * dy;
            let cut = y >= 9 && y % 3 == 0;
            s.push(if y == 17 {
                '='
            } else if y > 17 {
                // The light on the water narrows and breaks up.
                let reach = 0.95 - (y - 17) as f32 * 0.13;
                match (dx.abs() < reach, (x * 7 + y * 13) % 5) {
                    (true, 0..=2) => '~',
                    (_, 4) => '.',
                    _ => ' ',
                }
            } else if inside < 1. && !cut {
                match inside {
                    ..0.35 => '#',
                    ..0.65 => '%',
                    ..0.86 => '*',
                    _ => '+',
                }
            } else if (x * x * 7 + y * y * 13 + x * y * 5) % 61 == 3 && inside > 1.5 {
                '.'
            } else {
                ' '
            });
        }
        // Brightest at the top, as the sky's glow has it.
        let a = if y > 17 { 0.45 } else { 0.95 - y as f32 * 0.02 };
        art = art.child(line(13., a).line_height(px(15.)).child(s));
    }
    art
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let version = l.version_badge(cx);
    let who = l.who_plays().0;
    let slug = home
        .instance
        .as_ref()
        .map_or_else(|| "horizon".to_string(), |i| i.id.clone());
    let head = |name: String| {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .mt(px(16.))
            .child(line(14., 0.7).child(name))
            .child(div().flex_1().h(px(1.)).bg(white(0.25)))
    };
    let row = |id: String| {
        div()
            .id(SharedString::from(id))
            .flex()
            .items_center()
            .h(px(25.))
            .hover(|s| s.bg(white(0.14)))
    };
    let mut left = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .child(line(14., 0.7).child(format!(
            "{}@horizon:~/{slug}$ status",
            if who.is_empty() { "player" } else { &who }
        )))
        .child(line(34., 1.).mt(px(4.)).truncate().child(home.name()))
        .child(line(14., 0.85).truncate().child(home.played()))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .mt(px(14.))
                .child(cap("p"))
                .child(home.play)
                .children(version),
        )
        .child(head(tr("Worlds").to_lowercase()));
    for (i, w) in home.worlds.iter().take(6).enumerate() {
        let el = row(format!("prompt-world-{i}"))
            .child(cap((i + 1).to_string()))
            .child(
                line(14., 1.)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(w.name.clone()),
            )
            .child(line(14., 0.75).w(px(104.)).child(tr(w.mode).to_lowercase()))
            .child(line(14., 0.75).w(px(70.)).child(megabytes(w.size)))
            .child(
                line(14., 0.75)
                    .w(px(110.))
                    .child(glass_home::last_played(w.last_played)),
            );
        left = left.child(l.on_world(el, w, cx));
    }
    left = left.child(head(tr("Servers").to_lowercase()));
    for (i, (s, _)) in home.servers.iter().take(5).enumerate() {
        let (tone, state) = l.server_state(s);
        let up = matches!(tone, Tone::Live);
        let el = row(format!("prompt-server-{i}"))
            .child(
                line(14., if up { 1. } else { 0.5 })
                    .w(px(34.))
                    .child(if up { " *" } else { " -" }),
            )
            .child(
                line(14., 1.)
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(s.name.clone()),
            )
            .child(line(14., 0.75).w(px(200.)).truncate().child(s.ip.clone()))
            .child(line(14., 0.75).w(px(110.)).child(state.to_lowercase()));
        left = left.child(l.on_server(el, s, cx));
    }

    let mut right = div()
        .flex()
        .flex_col()
        .flex_none()
        .w(px(372.))
        .child(sun())
        .child(head(tr("Instances").to_lowercase()));
    let chosen = home.instance.as_ref().map(|i| i.id.clone());
    for i in &home.instances {
        let on = chosen.as_ref() == Some(&i.id);
        let el = row(format!("prompt-instance-{}", i.id))
            .child(line(14., 1.).w(px(34.)).child(if on { " >" } else { "" }))
            .child(
                line(14., if on { 1. } else { 0.75 })
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .child(i.name.clone()),
            )
            .child(line(14., 0.75).child(format!("{} h", i.played.as_secs() / 3600)));
        right = right.child(l.on_instance(el, i, cx));
    }
    right = right.child(
        div()
            .flex()
            .mt(px(4.))
            .child(line(14., 1.).flex_none().w(px(34.)).child("[ ]"))
            .child(line(14., 0.7).child(tr("Previous, next"))),
    );
    let mut holds = div().flex().flex_wrap().gap_x(px(16.)).mt(px(14.));
    for (tab, count) in &home.tabs {
        let (name, _) = glass_home_tabs::tab_label(*tab);
        let label = match count {
            Some(n) if *n > 0 => format!("{} ({n})", name.to_lowercase()),
            _ => name.to_lowercase(),
        };
        holds = holds.child(
            l.on_tab(
                div()
                    .id(SharedString::from(format!("prompt-tab-{tab:?}")))
                    .child(line(14., 0.9).underline().child(label)),
                *tab,
                cx,
            ),
        );
    }
    div()
        .flex()
        .gap(px(48.))
        .px(px(36.))
        .pt(px(22.))
        .pb(px(16.))
        .child(left)
        .child(right.child(holds))
}
