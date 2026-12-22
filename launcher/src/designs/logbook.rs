//! The Logbook: the Journal's days as the Workbench would keep them, one ruled line to an entry
//! with its time, mode, version and size. The instances and the servers stay in view.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let icon = (l.selected_instance().cloned()).map(|i| l.glass_instance_icon(&i, 40.));
    let name = diary::name(l, 160., 21., cx);
    let play = diary::play(l, cx);
    let mut list = div().flex().flex_col().mt(px(14.));
    for row in diary::rows(l, cx) {
        let el = workbench::row(SharedString::from(format!("log-{}", row.name)), row.lit)
            .h(px(32.))
            .pr(px(4.))
            .child(ui::icon(
                row.icon,
                16.,
                if row.lit {
                    accent_text()
                } else {
                    white(ink::BODY)
                },
            ))
            .child(
                ui::text(14., MEDIUM, 1.)
                    .flex_1()
                    .truncate()
                    .child(row.name),
            )
            .child(diary::row_end(l, &row, cx));
        list = list.child(diary::on_row(l, el, &row, cx));
    }
    let (instances_head, instances) = workbench::instances(l, cx);
    let foot = diary::foot(l, cx);
    let version = l.version_badge(cx);
    let rail = workbench::side(252.)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(12.))
                .px(px(4.))
                .children(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(name)
                        .child(div().flex().children(version)),
                ),
        )
        .child(div().flex().mt(px(12.)).px(px(4.)).children(play))
        .child(list)
        .child(instances_head)
        .child(instances)
        .child(foot.pt(px(10.)).border_t_1().border_color(white(0.08)));
    let head = diary::head(l, cx);
    diary::beside(rail, head, page)
}

pub(super) fn home(l: &mut Launcher, home: Home, cx: &mut Context<Launcher>) -> Div {
    let wide = !l.narrow();
    let cell = |width: f32, s: String| {
        ui::tabular(ui::text(13., LIGHT, ink::BODY))
            .flex_none()
            .w(px(width))
            .truncate()
            .child(s)
    };
    let time = |t: std::time::SystemTime| {
        chrono::DateTime::<chrono::Local>::from(t)
            .format("%H:%M")
            .to_string()
    };
    // The margin a page of a logbook has: the time, then the red line.
    let line = |t: String| {
        div()
            .flex()
            .child(
                ui::tabular(ui::text(13., LIGHT, ink::BODY))
                    .flex_none()
                    .w(px(52.))
                    .pt(px(12.))
                    .child(t),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(1.))
                    .mr(px(16.))
                    .bg(accent().opacity(0.55)),
            )
    };
    let mut log = div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .px(px(28.))
        .pt(px(16.))
        .pb(px(20.));
    let days = diary::days(home.worlds, home.shots);
    if days.is_empty() {
        log = log.child(diary::blank().pt(px(12.)));
    }
    for (n, day) in days.into_iter().take(14).enumerate() {
        log = log.child(
            div()
                .flex()
                .items_center()
                .gap(px(14.))
                .pt(px(if n == 0 { 0. } else { 14. }))
                .pb(px(6.))
                .child(title(16., 1.3).flex_none().child(diary::day_name(day.date)))
                .child(rule(0.12).flex_1()),
        );
        // The lines of a day, the latest first as the days are.
        let mut lines = Vec::new();
        for (k, w) in day.worlds.iter().enumerate() {
            let group = SharedString::from(format!("log-world-{n}-{k}"));
            let el = div()
                .id(group.clone())
                .group(group.clone())
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(12.))
                .h(px(44.))
                .hover(|s| s.bg(white(0.04)))
                .child(l.world_picture(w, 30., 30.))
                .child(
                    ui::text(14.5, MEDIUM, 1.)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(w.name.clone()),
                )
                .child(cell(74., tr(w.mode).to_string()))
                .when(wide, |d| {
                    d.child(cell(52., w.version.clone().unwrap_or_default()))
                        .child(cell(54., megabytes(w.size)))
                })
                .child(
                    ui::icon("play", 15., white(ink::DIM))
                        .mr(px(8.))
                        .group_hover(group, |s| s.text_color(accent_text())),
                );
            let el = l.on_world(el, w, cx);
            lines.push((w.last_played, line(time(w.last_played)).child(el)));
        }
        if let Some((_, first)) = day.shots.first() {
            let mut strip = div().flex().flex_1().min_w_0().gap(px(6.)).py(px(7.));
            for shot in day.shots.iter().take(4) {
                strip = strip.child(diary::photo(
                    l,
                    shot,
                    |d| d.w(px(150.)).h(px(84.)).rounded(px(5.)),
                    cx,
                ));
            }
            lines.push((first.taken, line(time(first.taken)).child(strip)));
        }
        lines.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
        log = log.children(lines.into_iter().map(|(_, line)| line));
    }
    let mut page = div().flex().child(log);
    if wide {
        let mut servers = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(264.))
            .px(px(22.))
            .pt(px(16.))
            .border_l_1()
            .border_color(white(0.08))
            .child(title(16., 1.3).pb(px(8.)).child(tr("Servers")));
        for (i, (s, _)) in home.servers.iter().take(12).enumerate() {
            let (tone, state) = l.server_state(s);
            let el = div()
                .id(SharedString::from(format!("log-server-{i}")))
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(38.))
                .border_t_1()
                .border_color(white(0.07))
                .hover(|s| s.bg(white(0.04)))
                .child(ui::dot(tone))
                .child(
                    ui::text(14., MEDIUM, 1.)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(s.name.clone()),
                )
                .child(ui::tabular(ui::text(13., LIGHT, ink::BODY)).child(state));
            servers = servers.child(l.on_server(el, s, cx));
        }
        page = page.child(servers);
    }
    page
}
