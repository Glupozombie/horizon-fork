//! Departures: the instance is a boarding pass, its worlds and servers are on a split-flap board
//! under it, and the pages hang on a yellow sign.
use super::*;

const PAPER: u32 = 0xf4f0e2;
const PRINT: u32 = 0x15181a;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let print = ui::color(PRINT);
    let mut sign = div()
        .flex()
        .flex_none()
        .items_center()
        .h(px(58.))
        .pl(px(40.))
        .pr(px(14.))
        .gap(px(4.))
        .bg(accent());
    for (page, name, icon, lit) in l.pages() {
        let el = div()
            .id(SharedString::from(format!("sign-{name}")))
            .flex()
            .items_center()
            .gap(px(9.))
            .h(px(40.))
            .px(px(14.))
            .rounded(px(4.))
            .when(lit, |d| d.bg(print))
            .when(!lit, |d| d.hover(|s| s.bg(print.opacity(0.12))))
            .child(ui::icon(icon, 19., if lit { accent() } else { print }))
            .child(
                ui::text(16., SEMI, 1.)
                    .text_color(if lit { accent() } else { print })
                    .child(name),
            );
        sign = sign.child(l.on_page(el, page, cx));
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
                .bg(ui::color(0x191c1f))
                .child(sign)
                .child(div().flex_1())
                .child(div().pr(px(28.)).child(tools)),
        )
        .child(page)
}

/// `text` on `n` flaps, cut or filled up to them.
fn flaps(text: &str, n: usize, colour: Hsla) -> Div {
    let mut letters: Vec<char> = text.to_uppercase().chars().collect();
    letters.resize(n, ' ');
    div()
        .flex()
        .flex_none()
        .gap(px(1.))
        .children(letters.into_iter().map(move |c| {
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(px(17.))
                .h(px(28.))
                .rounded(px(2.))
                .bg(ui::color(0x24282c))
                .font_family(theme::MONO)
                .text_size(px(18.))
                .line_height(px(28.))
                .text_color(colour)
                .child(c.to_string())
                // The hinge between the two halves.
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(14.))
                        .w_full()
                        .h(px(1.))
                        .bg(ui::color(0x0f1113)),
                )
        }))
}

/// Bars from `text`, as a ticket's code has them.
fn barcode(text: String) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |b, (), window, _| {
            let mut x = b.left();
            let mut seed = 0x811c_9dc5u32;
            for byte in text.bytes().cycle() {
                seed = (seed ^ u32::from(byte)).wrapping_mul(0x0100_0193);
                let (bar, gap) = (1 + seed % 4, 1 + (seed >> 8) % 3);
                if x + px(bar as f32) > b.right() {
                    break;
                }
                window.paint_quad(gpui::fill(
                    Bounds::new(point(x, b.top()), gpui::size(px(bar as f32), b.size.height)),
                    ui::color(PRINT),
                ));
                x += px((bar + gap) as f32);
            }
        },
    )
    .size_full()
}

fn printed(size: f32, weight: FontWeight, a: f32) -> Div {
    ui::text(size, weight, 1.).text_color(ui::color(PRINT).opacity(a))
}

fn field(name: &'static str, value: String) -> Div {
    div()
        .flex()
        .flex_col()
        .min_w_0()
        .child(printed(12.5, LIGHT, 0.7).child(name))
        .child(printed(17., SEMI, 1.).truncate().child(value))
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let icon = home
        .instance
        .as_ref()
        .map(|i| l.glass_instance_icon(i, 40.));
    let version = l.version_badge(cx);
    let (who, _) = l.who_plays();
    let time = home
        .instance
        .as_ref()
        .map(|i| instances::play_time(i.played))
        .unwrap_or_default();
    let last = home
        .instance
        .as_ref()
        .and_then(|i| i.last_played)
        .map_or_else(|| tr("Not played yet").to_string(), worlds_page::ago);
    let name = l.on_switch(
        div()
            .id("pass-name")
            .flex()
            .items_center()
            .gap(px(14.))
            .children(icon)
            .child(
                printed(42., SEMI, 1.)
                    .line_height(px(48.))
                    .truncate()
                    .child(home.name()),
            )
            .child(ui::icon(
                "arrow-down-01",
                20.,
                ui::color(PRINT).opacity(0.6),
            )),
        cx,
    );
    let name = div()
        .relative()
        .child(name)
        .children(l.instance_menu_at(56., false, cx));
    let hole = |top: bool| {
        let d = div()
            .absolute()
            .left(px(-13.))
            .size(px(26.))
            .rounded_full()
            .bg(ui::color(0x0f1113));
        if top {
            d.top(px(-13.))
        } else {
            d.bottom(px(-13.))
        }
    };
    let narrow = l.narrow();
    let pass = div()
        .flex()
        .h(px(206.))
        .child(
            div()
                .flex()
                .flex_1()
                .min_w_0()
                .gap(px(28.))
                .p(px(24.))
                .rounded_l(px(14.))
                .bg(ui::color(PAPER))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .flex_1()
                        .min_w_0()
                        .child(printed(13., LIGHT, 0.7).child(tr("Boarding pass")))
                        .child(name)
                        .child(div().flex_1())
                        .child(
                            div()
                                .flex()
                                .gap(px(40.))
                                .child(field(
                                    tr("Player"),
                                    if who.is_empty() { "—".into() } else { who },
                                ))
                                .child(field(tr("Time played"), time))
                                .child(field(tr("Last played"), last))
                                .child(field(tr("Worlds"), home.worlds.len().to_string())),
                        ),
                )
                .when(!narrow, |d| {
                    d.child(
                        div()
                            .flex_none()
                            .w(px(196.))
                            .h_full()
                            .child(barcode(home.name())),
                    )
                }),
        )
        .child(
            // The stub, torn off along its holes.
            div()
                .relative()
                .flex()
                .flex_col()
                .flex_none()
                .justify_between()
                .w(px(300.))
                .p(px(24.))
                .rounded_r(px(14.))
                .bg(ui::color(0x23272b))
                .border_l_2()
                .border_dashed()
                .border_color(ui::color(0x0f1113))
                .child(hole(true))
                .child(hole(false))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .items_start()
                        .gap(px(8.))
                        .child(ui::text(14., MEDIUM, ink::STRONG).child(tr("Ready to board")))
                        .children(version),
                )
                .child(home.play),
        );

    let wide = !narrow;
    let cream = white(1.);
    // The destination takes what room the other columns leave.
    let names = if wide {
        18 + ((l.window_width - 1164.) / 18.).clamp(0., 12.) as usize
    } else {
        18
    };
    let head = |s: &'static str, n: usize| {
        ui::text(13., MEDIUM, 1.)
            .text_color(accent_text())
            .flex_none()
            .w(px(n as f32 * 18. - 1.))
            .child(s)
    };
    let mut board = div().flex().flex_col().gap(px(5.)).child(
        div()
            .flex()
            .gap(px(16.))
            .child(head(tr("Last played"), 9))
            .child(head(tr("Destination"), names))
            .child(head(tr("Mode"), 9))
            .when(wide, |d| {
                d.child(head(tr("Version"), 6)).child(head(tr("Size"), 6))
            })
            .child(head(tr("Status"), 8)),
    );
    let row = |id: String| {
        div()
            .id(SharedString::from(id))
            .flex()
            .gap(px(16.))
            .hover(|s| s.opacity(0.78))
    };
    for (i, w) in home.worlds.iter().take(6).enumerate() {
        let when: chrono::DateTime<chrono::Local> = w.last_played.into();
        let days = (chrono::Local::now().date_naive() - when.date_naive()).num_days();
        let when = match days {
            0 => when.format("%H:%M").to_string(),
            1 => tr("Yesterday").to_string(),
            _ => when.format("%-d %b").to_string(),
        };
        let el = row(format!("board-world-{i}"))
            .child(flaps(&when, 9, cream))
            .child(flaps(&w.name, names, cream))
            .child(flaps(tr(w.mode), 9, cream))
            .when(wide, |d| {
                d.child(flaps(w.version.as_deref().unwrap_or("-"), 6, cream))
                    .child(flaps(&megabytes(w.size), 6, cream))
            })
            .child(if i == 0 {
                flaps(tr("Boarding"), 8, accent())
            } else {
                flaps(tr("Ready"), 8, cream)
            });
        board = board.child(l.on_world(el, w, cx));
    }
    if !home.servers.is_empty() {
        board = board.child(
            div()
                .flex()
                .gap(px(16.))
                .mt(px(8.))
                .child(head(tr("Players"), 9))
                .child(head(tr("Servers"), names))
                .when(wide, |d| d.child(head(tr("Address"), 22).w(px(407.))))
                .when(!wide, |d| d.child(head("", 9)))
                .child(head(tr("Status"), 8)),
        );
    }

    for (i, (s, _)) in home.servers.iter().take(5).enumerate() {
        let (tone, state) = l.server_state(s);
        let up = matches!(tone, Tone::Live);
        let el = row(format!("board-server-{i}"))
            .child(flaps(
                &if up {
                    state.replace(' ', "")
                } else {
                    String::new()
                },
                9,
                cream,
            ))
            .child(flaps(&s.name, names, cream))
            // As wide as the mode, version and size over it.
            .when(wide, |d| d.child(flaps(&s.ip, 22, cream).w(px(407.))))
            .when(!wide, |d| d.child(flaps("", 9, cream)))
            .child(if up {
                flaps(tr("Open"), 8, ui::live())
            } else {
                flaps(tr("Closed"), 8, white(0.55))
            });
        board = board.child(l.on_server(el, s, cx));
    }
    let mut gates = div().flex().flex_wrap().gap(px(8.));
    for (tab, count) in &home.tabs {
        let (name, icon) = glass_home_tabs::tab_label(*tab);
        let el = div()
            .id(SharedString::from(format!("gate-{tab:?}")))
            .flex()
            .items_center()
            .gap(px(9.))
            .h(px(36.))
            .px(px(12.))
            .rounded(px(4.))
            .bg(ui::color(0x191c1f))
            .hover(|s| s.bg(white(0.12)))
            .child(ui::icon(icon, 16., accent()))
            .child(ui::text(14., MEDIUM, 1.).child(name))
            .children(
                count
                    .filter(|n| *n > 0)
                    .map(|n| ui::text(14., LIGHT, ink::MUTED).child(n.to_string())),
            );
        gates = gates.child(l.on_tab(el, *tab, cx));
    }
    div()
        .flex()
        .flex_col()
        .gap(px(20.))
        .px(px(40.))
        .py(px(24.))
        .child(pass)
        .child(board)
        .child(gates)
}
