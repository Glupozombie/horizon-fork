//! The Logbook: the Journal's days as the Workbench would keep them, one ruled line to an entry
//! with its time, mode, version and size. The instances and the servers stay in view.
use super::*;

pub(super) fn frame(l: &mut Launcher, page: AnyElement, cx: &mut Context<Launcher>) -> Div {
    let icon = (l.selected_instance().cloned()).map(|i| l.glass_instance_icon(&i, 40.));
    let name = diary::name(l, 160., 21., cx);
    let play = diary::play(l, cx);
    // In a small window an open row takes its room from the rows, not from all the instances.
    let mut list = div()
        .id("log-rows")
        .flex()
        .flex_col()
        .min_h_0()
        .overflow_y_scroll()
        .mt(px(14.));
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
            );
        list = list
            .child(diary::on_row(l, el, &row, cx))
            .children(diary::under(l, &row, 26., cx));
    }
    let (instances_head, instances) = workbench::instances(l, cx);
    let foot = diary::foot(l, 228., cx);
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
        .child(instances.min_h(px(68.)))
        .child(foot.pt(px(10.)).border_t_1().border_color(white(0.08)));
    let head = diary::head(l);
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
    let days = diary::days(l, home.worlds);
    if days.is_empty() {
        log = log.child(diary::blank().pt(px(12.)));
    }
    for (n, day) in days.iter().enumerate() {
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
        for (k, entry) in day.entries.iter().enumerate() {
            let open = entry.open(l);
            let group = SharedString::from(format!("log-entry-{n}-{k}"));
            let el = div()
                .id(group.clone())
                .group(group.clone())
                .flex()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap(px(12.))
                .h(px(44.))
                .when(open, |d| d.hover(|s| s.bg(white(0.04))))
                .child(entry.picture(l, 30.))
                .child(
                    ui::text(14.5, MEDIUM, 1.)
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(entry.name()),
                )
                .child(cell(92., entry.kind().into()))
                .child(cell(82., entry.state(l).unwrap_or_default()))
                .when(wide, |d| d.child(cell(44., entry.version())))
                .child(div().flex().w(px(24.)).when(open, |d| {
                    d.child(
                        ui::icon("play", 15., white(ink::DIM))
                            .group_hover(group, |s| s.text_color(accent_text())),
                    )
                }));
            let el = entry.on(l, el, cx);
            log = log.child(line(entry.clock()).child(el));
        }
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
