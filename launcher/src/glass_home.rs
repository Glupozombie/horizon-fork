//! Home's head in the glass look (the mockup's `HomeView`, `launcher-views.tsx`): the instance's
//! edition, its icon and name, how long it was played, then Play with its menu, the version, the
//! instance's mods and its folders, and joining a friend on the right. Dark appearance only.
use super::*;
use crate::glass_ui::{self as ui, white};
use gpui::deferred;
use horizon_theme::glass::{fill, ink, radius};

const MOD_SCAN_BUSY_LABEL: &str = "Reading the mods";

/// Why Home's version chip carries the Outdated warning treatment.
enum OutdatedChip {
    /// Known earlier Minecraft version (e.g. `"26.3"`).
    Minecraft(String),
    /// Retained listed legacy release without Minecraft metadata in a grouped catalog.
    Legacy,
}

/// The Version menu's state (Home's picker).
#[derive(Default)]
pub(super) struct PickerState {
    /// The menu is open (the old look's; the glass look keeps versions in instance settings).
    pub(super) open: bool,
}

impl Launcher {
    /// The head: what Home shows above its tabs. `tag`: the Horizon version it plays (empty for a
    /// Java instance); `prepared`: whether that version's files are ready.
    pub(super) fn glass_home_head(
        &mut self,
        tag: &str,
        prepared: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let java = self.selected_instance().and_then(|i| i.java.clone());
        // The clean look: Play and its menu, nothing else. The folder and instance settings are
        // in the menu; friends join through the Servers page.
        let actions = div()
            .mt(px(32.))
            .flex()
            .items_center()
            .child(self.play_group(tag, prepared || java.is_some(), cx));
        div()
            .flex()
            .flex_col()
            .min_w_0()
            .pt(px(64. - crate::glass::CONTENT_INSET))
            .child(motion::enter(
                ElementId::named_usize("home-title", self.switches),
                1,
                self.home_title(cx),
            ))
            .child(motion::enter(
                ElementId::named_usize("home-actions", self.switches),
                3,
                actions,
            ))
            .children(self.prepare_notice(cx).map(|notice| notice.mt(px(12.))))
            .children(self.held_notice(cx).map(|notice| notice.mt(px(12.))))
            .children(
                self.client_error
                    .clone()
                    .map(|error| play_notice(error, &self.theme).mt(px(12.))),
            )
    }

    /// The instance's icon and its name in Bricolage: together the instance switcher. A click
    /// opens the menu of the player's instances, with New instance at its foot.
    fn home_title(&mut self, cx: &mut Context<Self>) -> Div {
        let Some(instance) = self.selected_instance().cloned() else {
            return div();
        };
        let cut = ui::cut(
            cx,
            &self.rooms,
            "home-title",
            &instance.name,
            crate::design::display(),
            44.,
            FontWeight::SEMIBOLD,
        );
        let whats_new = self.whats_new_link(cx);
        let open = self.instance_menu;
        let switcher = div()
            .id("home-switcher")
            .flex()
            .items_center()
            .gap(px(16.))
            .min_w_0()
            .pr(px(12.))
            .rounded(px(crate::design::r(radius::LARGE)))
            .cursor_pointer()
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if this.closed_by_this_press(event) {
                    return;
                }
                this.instance_menu = !this.instance_menu;
                cx.notify();
            }))
            .child(self.glass_instance_icon(&instance, 56.))
            .child(
                div()
                    .id("home-title")
                    .relative()
                    .min_w_0()
                    .truncate()
                    .font_family(crate::design::display())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_size(px(44.))
                    .line_height(px(48.))
                    .text_color(white(ink::FULL))
                    // A long name is cut at the header's width: the whole of it on hover.
                    .when(cut, |d| d.tooltip(ui::tip(instance.name.clone())))
                    .child(ui::room(&self.rooms, "home-title".into()))
                    .child(instance.name),
            )
            .child(
                ui::icon("arrow-down-01", 22., white(ink::QUIET)).with_transformation(
                    gpui::Transformation::rotate(gpui::radians(if open {
                        std::f32::consts::PI
                    } else {
                        0.
                    })),
                ),
            );
        div()
            .mt(px(16.))
            .flex()
            .items_center()
            .gap(px(16.))
            .min_w_0()
            .child(
                div()
                    .relative()
                    .min_w_0()
                    .child(switcher)
                    .children(self.instance_menu_popover(cx)),
            )
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .children(self.version_badge(cx))
                    .children(whats_new),
            )
    }

    /// A Horizon instance's Minecraft version label (`"26.4 · Latest"` or `"26.3 · Dec 13"`) and,
    /// when it plays an outdated build (an earlier Minecraft version or a listed legacy untagged
    /// release in a grouped catalog), the warning reason.
    fn minecraft_chip(
        &self,
        instance: &horizon_launcher::instances::Instance,
    ) -> Option<(String, Option<OutdatedChip>)> {
        if instance.java.is_some() {
            return None;
        }
        let Load::Ready(releases) = &self.releases else {
            return None;
        };
        let newest = releases
            .iter()
            .find(|r| r.nightly.is_some() && !r.prerelease);
        let tag = instance
            .version
            .as_deref()
            .or_else(|| self.version_of(instance).map(String::as_str))
            .or_else(|| newest.map(|r| r.tag.as_str()))?;
        let grouped = horizon_launcher::version_groups::groups(releases);
        let build = releases.iter().find(|r| r.tag == tag);
        if let Some(minecraft) = self.minecraft_of_tag(tag) {
            let when = match build {
                Some(build) if newest.is_some_and(|n| n.tag == build.tag) => {
                    tr("Latest").to_string()
                }
                Some(build) => glass_versions::published(&build.date, ""),
                None => horizon_launcher::nightly::published(tag)
                    .map(|(date, _)| glass_versions::published(&date, ""))
                    .unwrap_or_else(|| self.version_label(tag)),
            };
            let outdated = grouped
                .as_ref()
                .filter(|g| g.current.minecraft != minecraft)
                .map(|_| OutdatedChip::Minecraft(minecraft.to_owned()));
            return Some((format!("{minecraft} · {when}"), outdated));
        }
        if grouped.is_some() && build.is_some() {
            return Some((self.sheet_version(instance), Some(OutdatedChip::Legacy)));
        }
        None
    }

    /// What the instance plays, beside its name: the Minecraft version (and build day), quiet; or,
    /// when that build is outdated, a warning chip with the reason that opens the instance's
    /// installation settings.
    pub(super) fn version_badge(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let instance = self.selected_instance()?.clone();
        let (label, outdated) = match self.minecraft_chip(&instance) {
            Some((label, outdated)) => (label, outdated),
            None => (self.sheet_version(&instance), None),
        };
        let id = SharedString::from("home-version");
        let warn = ui::warn();
        let open = cx.listener(move |this, _: &ClickEvent, _, cx| {
            if let Some(i) = this.selected_instance().cloned() {
                this.open_instance_sheet(i, glass_sheet::SheetTab::Installation);
            }
            cx.notify();
        });
        let chip = div()
            .id(id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(32.))
            .px(px(12.))
            .rounded(px(crate::design::r(radius::CONTROL)))
            .cursor_pointer()
            .border_1()
            .font_family(crate::design::font())
            .text_size(px(13.5))
            .on_click(open);
        Some(match outdated {
            Some(reason) => {
                let tip = match reason {
                    OutdatedChip::Minecraft(version) => trf(
                        "Minecraft {version} is outdated and no longer supported. Change the version in instance settings.",
                        &[("version", &version)],
                    ),
                    OutdatedChip::Legacy => format!(
                        "{} — {}",
                        tr("Outdated · Unsupported"),
                        tr("Change the version in instance settings"),
                    ),
                };
                track_hover(
                    chip.bg(ui::danger().opacity(0.20))
                        .border_color(warn.opacity(0.85))
                        .text_color(white(ink::FULL))
                        .child(ui::icon("information-circle", 16., warn).relative())
                        .child(div().relative().child(label))
                        .child(div().relative().child(glass_versions::outdated_tag()))
                        .tooltip(ui::tip(tip)),
                    id,
                )
            }
            None => track_hover(
                chip.when(crate::design::active(), |d| d.px_0())
                    .text_color(white(ink::SOFT))
                    .child(ui::hover_edge(
                        &id,
                        crate::design::r(radius::CONTROL),
                        fill::HOVER,
                    ))
                    .child(div().relative().child(label))
                    .tooltip(ui::tip(tr("Change the version in instance settings"))),
                id,
            ),
        })
    }

    /// The instance switcher's menu: every Horizon instance, the chosen one ticked, then New
    /// instance.
    fn instance_menu_popover(&mut self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        self.instance_menu_at(64., false, cx)
    }

    /// The instance menu, `top` px under its button (or, negative, that far above its foot),
    /// from its left edge or (`right`) its right.
    pub(super) fn instance_menu_at(
        &mut self,
        top: f32,
        right: bool,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        if !self.instance_menu {
            return None;
        }
        let t = self.theme;
        let soft = self.look.accent_soft;
        let now = self.selected_instance().map(|i| i.id.clone());
        let mut menu = ui::popover(300.)
            .id("instance-menu")
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.instance_menu = false;
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }));
        let list: Vec<_> = self
            .instances
            .list
            .iter()
            .filter(|i| {
                i.java.is_none()
                    && matches!(
                        i.kind,
                        horizon_launcher::instances::Kind::Default
                            | horizon_launcher::instances::Kind::Own
                    )
            })
            .cloned()
            .collect();
        for i in list {
            let chosen = now.as_deref() == Some(i.id.as_str());
            let id = SharedString::from(format!("instance-pick-{}", i.id));
            let icon = self.glass_instance_icon(&i, 30.);
            let picked = i.clone();
            menu = menu.child(crate::keyboard(
                div()
                    .id(id)
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .h(px(48.))
                    .px(px(10.))
                    .rounded(px(crate::design::r(radius::CONTROL)))
                    .cursor_pointer()
                    .hover(|s| s.bg(white(0.07)))
                    .child(icon)
                    .child(
                        ui::text(14., FontWeight::MEDIUM, ink::FULL)
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(i.name.clone()),
                    )
                    .when(chosen, |d| {
                        d.child(ui::icon("tick-02", 16., ui::color(soft)))
                    })
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.instance_menu = false;
                        this.select_instance(&picked);
                        cx.notify();
                    })),
                &t,
            ));
        }
        menu = menu.child(div().mt(px(4.)).child(
            ui::menu_row("instance-new", "plus-sign", tr("New instance"), false, &t).on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.instance_menu = false;
                    this.open_instance_dialog(None);
                    cx.notify();
                }),
            ),
        ));
        // The diary designs have no search.
        if !crate::design::diary() {
            menu = menu.child(
                ui::text(12., FontWeight::NORMAL, ink::FAINT)
                    .px(px(10.))
                    .pt(px(8.))
                    .pb(px(4.))
                    .child(trf(
                        "Press {keys} to find any instance or command",
                        &[(
                            "keys",
                            if cfg!(target_os = "macos") {
                                "⌘K"
                            } else {
                                "Ctrl K"
                            },
                        )],
                    )),
            );
        }
        let at = div().absolute();
        let at = if top < 0. {
            at.bottom(px(-top))
        } else {
            at.top(px(top))
        };
        let at = if right { at.right_0() } else { at.left_0() };
        Some(deferred(at.child(menu)))
    }

    /// Browse's instance picker: where installs go, the same menu as Home's title.
    pub(super) fn browse_instance_picker(&mut self, cx: &mut Context<Self>) -> Option<Div> {
        let instance = self.selected_instance().cloned()?;
        let open = self.instance_menu;
        let button = div()
            .id("browse-instance")
            .flex()
            .items_center()
            .gap(px(10.))
            .h(px(36.))
            .pl(px(6.))
            .pr(px(12.))
            .rounded(px(crate::design::r(radius::CONTROL)))
            .cursor_pointer()
            .when(open, |d| d.bg(white(fill::ROW_HOVER)))
            .hover(|s| s.bg(white(fill::ROW_HOVER)))
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                if this.closed_by_this_press(event) {
                    return;
                }
                this.instance_menu = !this.instance_menu;
                cx.notify();
            }))
            .child(self.glass_instance_icon(&instance, 24.))
            .child(
                ui::text(14., FontWeight::MEDIUM, ink::FULL)
                    .max_w(px(220.))
                    .truncate()
                    .child(instance.name.clone()),
            )
            .child(ui::icon("arrow-down-01", 16., white(ink::QUIET)));
        Some(
            div()
                .relative()
                .flex_none()
                .child(button)
                .children(self.instance_menu_at(44., true, cx)),
        )
    }

    /// Play and its ⋯ menu (`PlayGroup`): Stop while the game runs, Update when the launcher's
    /// version has a newer one, the progress while preparing, updating or starting.
    pub(super) fn play_group(&mut self, tag: &str, ready: bool, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let shape = crate::design::play_shape();
        let accent = ui::color(shape.fill.unwrap_or(self.look.accent));
        let state = self.selected_game_state();
        let any_game_active = !matches!(state, SelectedGameState::Idle);
        let is_selected_running = matches!(state, SelectedGameState::SelectedRunning { .. });
        let is_selected_starting = matches!(state, SelectedGameState::SelectedStarting);
        let other_game = match state {
            SelectedGameState::OtherRunning { id } => {
                let (name, has_home) = other_game_info(&self.instances.list, id);
                Some((
                    frame::RowPhase::Running,
                    other_game_label(frame::RowPhase::Running, name),
                    !has_home,
                ))
            }
            SelectedGameState::OtherStarting { id } => {
                let (name, has_home) = other_game_info(&self.instances.list, id);
                Some((
                    frame::RowPhase::Starting,
                    other_game_label(frame::RowPhase::Starting, name),
                    !has_home,
                ))
            }
            _ => None,
        };
        let is_quiet_game = is_selected_running || other_game.is_some();
        let other_without_home = other_game.as_ref().is_some_and(|(_, _, no_home)| *no_home);
        let other_is_running = matches!(state, SelectedGameState::OtherRunning { .. });
        let other_is_starting = matches!(state, SelectedGameState::OtherStarting { .. });
        let follows = self
            .selected_instance()
            .is_some_and(|i| i.follows_horizon());
        let stable = self
            .selected_instance()
            .is_some_and(|i| i.channel == horizon_launcher::instances::Channel::Stable);
        // A Stable instance follows the newest stable build, not each Nightly.
        let stable_update = self.stable_update(tag);
        let update = if stable {
            stable_update.as_ref().map(|r| r.tag.clone())
        } else {
            self.updates
                .horizon
                .as_ref()
                .filter(|_| follows && !tag.is_empty())
                .map(|r| r.tag.clone())
        };
        let installing = update
            .as_ref()
            .and_then(|u| self.installing.as_ref().filter(|(t, _)| t == u))
            .map(|(_, p)| *p);
        // The version this instance keeps, downloading since it was made or edited to play it.
        let own = self
            .selected_instance()
            .and_then(|i| i.version.as_ref())
            .and_then(|v| {
                let queued = self
                    .install_queue
                    .iter()
                    .any(|request| request.release.tag == *v);
                let running = self.installing.as_ref().filter(|(t, _)| t == v);
                running.map(|(_, p)| Some(*p)).or(queued.then_some(None))
            });
        let mine = self
            .selected_instance()
            .is_some_and(|i| self.native_for.as_deref() == Some(i.id.as_str()));
        let building = mine && self.native_step.is_some();
        // Native mods that changed since the last build: Play builds them first, one button.
        let mods = self
            .selected_instance()
            .filter(|i| i.java.is_none() && !building);
        // While a switched mod is read again, the button keeps its look; a press waits for it.
        let mod_state = mods.and_then(|i| self.native_state_shown(i, cx));
        let needs_build = matches!(
            mod_state,
            Some(native_status::State::NotBuilt | native_status::State::Outdated)
        );
        let waiting_for_update = stable && update.is_some() && self.stable_update_waits();
        let busy: Option<(SharedString, Option<f32>)> =
            match (installing, self.preparing, is_selected_starting) {
                (Some(p), _, _) => Some((tr("Updating").into(), Some(p))),
                (_, _, _) if own.is_some() => Some((tr("Installing").into(), own.flatten())),
                // A Stable update never replaces another download: it waits, and says so.
                _ if waiting_for_update => Some((tr("Waiting for another download").into(), None)),
                (_, true, _) => Some((
                    tr("Preparing").into(),
                    home::download_progress().map(|(d, n)| d as f32 / n.max(1) as f32),
                )),
                (_, _, true) => Some((
                    self.play_step
                        .now()
                        .unwrap_or(tr("Starting"))
                        .to_owned()
                        .into(),
                    None,
                )),
                // This instance's mods building (Build and play): the build's overall progress,
                // the same figure as its card.
                _ if building => Some((
                    match self.native_stopping {
                        true => tr("Stopping the build…").into(),
                        false => tr("Building mods").into(),
                    },
                    self.native_progress
                        .map(|p| build_mode::percent(Some(p)) as f32 / 100.),
                )),
                _ if wait_for_mod_scan(any_game_active, mods.is_some() && mod_state.is_none())
                    && ready
                    && update.is_none() =>
                {
                    Some((tr(MOD_SCAN_BUSY_LABEL).into(), None))
                }
                // One build at a time: another instance's build first, and this one says whose.
                _ if needs_build && self.native_step.is_some() => Some((
                    trf(
                        "Waiting for {instance}",
                        &[(
                            "instance",
                            self.native_for
                                .as_deref()
                                .and_then(|id| self.instances.list.iter().find(|i| i.id == id))
                                .map_or("", |i| i.name.as_str()),
                        )],
                    )
                    .into(),
                    None,
                )),
                _ => None,
            };
        // What is drawn on the accent takes its own ink (white on the default violet), in the
        // light look too, where `white` is the page's dark ink; Stop and the other-instance
        // status pill sit on a quiet fill.
        let on_accent = ui::color(shape.ink.unwrap_or(self.look.on_accent));
        let glyph = if is_quiet_game && busy.is_none() {
            white(ink::FULL)
        } else {
            on_accent
        };
        // The instance's menu: its own square beside Play, flat like it.
        let side = |id: &'static str| {
            div()
                .id(id)
                .occlude()
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .size(px(shape.height))
                .rounded(px(shape.radius))
                .cursor_pointer()
                // Only a highlight under the pointer: no button at rest.
                .hover(|s| s.bg(white(fill::ROW_HOVER)))
        };
        // ⋯ opens the instance's settings: its name, icon, version, folder and the rest.
        let more = side("play-more")
            .child(ui::icon("more-horizontal", 20., white(ink::FULL)))
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                cx.stop_propagation();
                if let Some(i) = this.selected_instance().cloned() {
                    this.open_instance_sheet(i, glass_sheet::SheetTab::General);
                }
                cx.notify();
            }));
        // A build under way, a start's pre-launch command (for this instance, or for a starting
        // game with no Home view of its own), or a running game with no Home view of its own (a
        // ported/registry modpack) can be stopped here.
        let stop_pre_launch = (is_selected_starting || (other_is_starting && other_without_home))
            && self.pre_launch_stoppable();
        let stop_other = other_is_running && other_without_home && busy.is_none();
        let prepare_stop = prepare_stop(
            self.prepare_job.is_some(),
            installing,
            own,
            waiting_for_update || building || stop_pre_launch,
        );
        let stop_prepare = prepare_stop == Some(PrepareStop::Inline);
        let more = if building || stop_pre_launch || stop_other || stop_prepare {
            side("play-cancel")
                .child(ui::icon("stop", 18., white(ink::FULL)))
                .tooltip(ui::tip(if building {
                    tr("Stop the build")
                } else if stop_prepare {
                    tr("Cancel preparation")
                } else {
                    tr("Stop")
                }))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    cx.stop_propagation();
                    if building {
                        // A second press while it stops would only stop it again.
                        if !this.native_stopping {
                            this.stop_native_build();
                        }
                    } else if stop_prepare {
                        this.cancel_preparation();
                    } else if stop_pre_launch {
                        this.stop_pre_launch();
                    } else {
                        this.stop_client();
                    }
                    cx.notify();
                }))
        } else {
            more
        };
        let base = div()
            .relative()
            .flex()
            .items_center()
            .flex_none()
            // At least the mockup's width, wider when the label needs it ("Prepare & play",
            // "Sign in to play", a long translation).
            .min_w(px(shape.width))
            .h(px(shape.height))
            .cut_straight()
            .rounded(px(shape.radius));
        let body = |label: SharedString, icon: &'static str| {
            div()
                .flex()
                .flex_1()
                .h_full()
                .items_center()
                .justify_center()
                .gap(px(10.))
                .px(px(shape.height * 0.375))
                .whitespace_nowrap()
                .font_family(shape.font)
                .text_size(px(shape.size))
                .font_weight(FontWeight::SEMIBOLD)
                // The glyph leans into the press while the pointer is on Play, and eases back
                // when it leaves.
                .child(crate::hover_move(
                    &SharedString::from("play"),
                    div().id("play-glyph").flex().flex_none().child(ui::icon(
                        icon,
                        shape.size + 2.,
                        glyph,
                    )),
                    |d, t| d.left(px(3. * t)),
                ))
                .child(label)
        };
        let busy_none = busy.is_none();
        let group = match busy {
            Some((label, progress)) => base
                .bg(accent.opacity(0.35))
                .child(ui::filled(shape.radius, progress.unwrap_or(0.), accent))
                .child(
                    ui::tabular(div())
                        .relative()
                        .flex()
                        .flex_1()
                        .justify_center()
                        .px(px(16.))
                        .whitespace_nowrap()
                        .text_color(on_accent)
                        .font_family(shape.font)
                        .text_size(px((shape.size - 2.).min(22.)))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(play_busy_caption(&label, progress)),
                ),
            None if is_selected_running => base.bg(white(0.14)).child(
                body(tr("Stop").into(), "stop")
                    .id("play")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.stop_client();
                        cx.notify();
                    })),
            ),
            None if other_game.is_some() => {
                let (phase, label, _) = other_game.unwrap();
                let dot_tone = match phase {
                    frame::RowPhase::Running => ui::Tone::Live,
                    frame::RowPhase::Starting => ui::Tone::Busy,
                };
                base.max_w(px(280.))
                    .bg(white(0.14))
                    .text_color(white(ink::FULL))
                    .child(
                        div()
                            .id("play")
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .items_center()
                            .justify_center()
                            .gap(px(10.))
                            .px(px(18.))
                            .font_family(crate::design::font())
                            .text_size(px(15.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .cursor_default()
                            .tooltip(ui::tip(label.clone()))
                            .child(ui::dot(dot_tone))
                            .child(div().min_w_0().truncate().child(label)),
                    )
            }
            None => {
                let owner = if horizon_launcher::developer_offline::selected() {
                    Some(true)
                } else {
                    self.owner
                };
                // `HORIZON_LAUNCHER_PREVIEW_OWNER=1`: Play as for an owner with the game's files
                // ready, to drive Build and play in debug builds without a sign-in.
                let preview = cfg!(debug_assertions)
                    && std::env::var_os("HORIZON_LAUNCHER_PREVIEW_OWNER").is_some_and(|v| v == "1");
                let (ready, owner) = if preview {
                    (true, Some(true))
                } else {
                    (ready, owner)
                };
                let press = play_press(ready, owner, self.pending_build_import.is_some());
                let build_first =
                    needs_build && update.is_none() && matches!(press, PlayPress::Play);
                let (label, icon) = match &update {
                    Some(_) => (tr("Update"), "download-04"),
                    None if build_first => (tr("Build and play"), "hammer"),
                    None => (tr(play_label(press, owner)), "play"),
                };
                let main = crate::track_hover(
                    body(label.into(), icon).id("play").cursor_pointer(),
                    SharedString::from("play"),
                );
                let main = match (&update, press) {
                    (None, PlayPress::Play) if build_first => {
                        main.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if this.native_state_pending(cx) {
                                return;
                            }
                            if this.play_blocked_by_migration() {
                                cx.notify();
                                return;
                            }
                            this.play_after_build = this.selected_instance().map(|i| i.id.clone());
                            if this.settings.native_mods_allowed_at.is_some() {
                                this.build_native();
                            } else {
                                this.request_native_build_consent();
                            }
                            cx.notify();
                        }))
                    }
                    (Some(_), _) if stable => {
                        main.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            if let Some(release) = stable_update.clone() {
                                this.install_stable_update(release);
                            }
                            cx.notify();
                        }))
                    }
                    (Some(_), _) => main.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.install_update();
                        cx.notify();
                    })),
                    (None, PlayPress::Play) => {
                        main.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            if this.native_state_pending(cx) {
                                return;
                            }
                            this.picker.open = false;
                            this.play();
                            cx.notify();
                        }))
                    }
                    (None, PlayPress::PrepareThenPlay) => {
                        main.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.picker.open = false;
                            this.prepare_and_play();
                            cx.notify();
                        }))
                    }
                    // No account here owns the game: the button says "Sign in to play", so a
                    // press signs in, as the top bar's Sign in with Microsoft does.
                    (None, PlayPress::Nothing) if owner == Some(false) => {
                        main.on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                            this.picker.open = false;
                            this.sign_in_to_play();
                            cx.notify();
                        }))
                    }
                    (None, PlayPress::Nothing) => main.opacity(0.5).cursor_default(),
                };
                // The clean look: one flat accent fill.
                base.bg(accent).text_color(on_accent).child(main)
            }
        };
        // Ready to play: the accent's glow comes up under the pointer, a press dims it.
        let primary = !any_game_active && busy_none;
        let group = group
            .id("play-group")
            .group("play-glyph")
            .when(shape.grow, |d| d.flex_1())
            .when(primary, |d| {
                d.hover(|s| s.opacity(0.9)).active(|s| s.opacity(0.82))
            });
        // Play and its menu are each pressed on their own, so each takes the focus; the group,
        // which presses nothing, doesn't.
        let more = keyboard(more, &t);
        let wrap = div()
            .relative()
            .flex()
            .items_center()
            .gap(px(8.))
            .when(shape.grow, |d| d.w_full())
            .child(group)
            .child(more);
        // Don't attach the preparation's Stop to an unrelated download's
        // progress, or replace a build's own Stop.
        if prepare_stop == Some(PrepareStop::Separate) {
            let cancel = hero_button("cancel-prepare", "stop", tr("Cancel preparation").into())
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.cancel_preparation();
                    cx.notify();
                }));
            return div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(wrap)
                .child(keyboard(cancel, &t));
        }
        wrap
    }

    /// "What's new" beside the version button: the Versions page with the played build's notes
    /// open.
    fn whats_new_link(&self, cx: &mut Context<Self>) -> Option<Stateful<Div>> {
        let tag = self.whats_new_tag()?;
        Some(
            hero_button("home-whats-new", "sparkles", tr("What's new").into()).on_click(
                cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.whats_new_open = Some(std::iter::once(tag.clone()).collect());
                    this.go(Page::Versions);
                    cx.notify();
                }),
            ),
        )
    }
}

pub(super) fn play_notice(message: String, t: &Theme) -> Div {
    let copied = message.clone();
    crate::glass::plate(crate::design::r(radius::PANEL))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .child(ui::icon("information-circle", 18., ui::danger()))
                .child(
                    ui::text(14., FontWeight::NORMAL, ink::FULL)
                        .flex_1()
                        .min_w_0()
                        .debug_selector(|| "home-play-notice-message".into())
                        .child(message),
                ),
        )
        .child(
            div().flex().child(
                ui::button(
                    notice_copy_id(&copied).into(),
                    tr("Copy error").to_string().into(),
                    crate::Kind::Ghost,
                    t,
                )
                .debug_selector(|| "home-play-notice-copy".into())
                .on_click(move |_, _, cx| {
                    copy_to_clipboard(cx, gpui::ClipboardItem::new_string(copied.clone()));
                }),
            ),
        )
}

/// One of the two buttons at the hero title's right: 40 px glass with an 18 px icon and its
/// label, the icons in one stroke and ink so the pair reads as one.
fn hero_button(id: &'static str, icon: &'static str, label: SharedString) -> Stateful<Div> {
    let id = SharedString::from(id);
    let group = SharedString::from(format!("{id}-group"));
    track_hover(
        div()
            .id(id.clone())
            .group(group.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(8.))
            .h(px(40.))
            .pl(px(14.))
            .pr(px(16.))
            .rounded(px(crate::design::r(radius::CONTROL)))
            .bg(white(fill::BUTTON))
            .cursor_pointer()
            .font_family(crate::design::font())
            .text_size(px(14.))
            .line_height(px(20.))
            .font_weight(FontWeight::MEDIUM)
            .text_color(white(ink::BODY))
            .hover(|s| s.text_color(white(ink::FULL)))
            .active(|s| s.bg(white(0.18)))
            .child(ui::hover_edge(&id, crate::design::r(radius::CONTROL), 0.06))
            .child(
                ui::icon(icon, 18., white(ink::STRONG))
                    .group_hover(group, |s| s.text_color(white(ink::FULL)))
                    .relative(),
            )
            .child(div().relative().child(label)),
        id,
    )
}

/// When something was last played, as the mockup writes it: "just now", "25 min ago", "2 hours
/// ago" within a day, then "yesterday", then the day ("Oct 31").
pub(super) fn last_played(when: std::time::SystemTime) -> String {
    let local: chrono::DateTime<chrono::Local> = when.into();
    since(
        std::time::SystemTime::now()
            .duration_since(when)
            .unwrap_or_default(),
        (chrono::Local::now().date_naive() - local.date_naive()).num_days(),
        &local.format("%Y-%m-%d").to_string(),
    )
}

/// [`last_played`] from how long ago it was, how many calendar days back, and its date.
fn since(ago: Duration, days: i64, date: &str) -> String {
    match ago.as_secs() / 60 {
        0 => tr("just now").into(),
        m @ 1..=59 => trf("{count} min ago", &[("count", &m.to_string())]),
        60..=119 => tr("1 hour ago").into(),
        m if m < 24 * 60 => trf("{count} hours ago", &[("count", &(m / 60).to_string())]),
        _ if days <= 1 => tr("yesterday").into(),
        _ => glass_versions::published(date, ""),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PrepareStop {
    Inline,
    Separate,
}

fn prepare_stop(
    active: bool,
    updating: Option<f32>,
    installing: Option<Option<f32>>,
    occupied: bool,
) -> Option<PrepareStop> {
    active.then_some(if updating.is_some() || installing.is_some() || occupied {
        PrepareStop::Separate
    } else {
        PrepareStop::Inline
    })
}

fn play_busy_caption(label: &str, progress: Option<f32>) -> String {
    match progress {
        Some(p) => format!("{label} {:.0}%", p * 100.),
        None => format!("{label}…"),
    }
}

fn wait_for_mod_scan(running: bool, pending: bool) -> bool {
    !running && pending
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    async fn play_notice_wraps_long_errors(cx: &mut gpui::TestAppContext) {
        struct ErrorNotice;

        impl Render for ErrorNotice {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(300.)).child(play_notice(
                    "Could not read the instance settings. Check the file permissions and retry saving your settings.".into(),
                    &Theme::for_appearance(
                        backend::Appearance::Dark,
                        horizon_launcher::themes::Accent::VIOLET,
                        gpui::WindowAppearance::Dark,
                    ),
                ))
            }
        }

        let (_, window) = cx.add_window_view(|_, _| ErrorNotice);
        let message = window.debug_bounds("home-play-notice-message").unwrap();
        assert!(message.right() <= px(300.));
        assert!(message.size.height > px(20.), "the error wraps");
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    async fn play_notice_offers_a_copy_error_button(cx: &mut gpui::TestAppContext) {
        struct ErrorNotice;

        impl Render for ErrorNotice {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div().w(px(300.)).child(play_notice(
                    "Could not read the instance settings.".into(),
                    &Theme::for_appearance(
                        backend::Appearance::Dark,
                        horizon_launcher::themes::Accent::VIOLET,
                        gpui::WindowAppearance::Dark,
                    ),
                ))
            }
        }

        let (_, window) = cx.add_window_view(|_, _| ErrorNotice);
        let copy = window.debug_bounds("home-play-notice-copy").unwrap();
        assert!(copy.size.width > px(0.) && copy.size.height > px(0.));
    }

    #[test]
    fn an_unrelated_install_keeps_its_progress_and_prepare_gets_its_own_stop() {
        use PrepareStop::{Inline, Separate};
        for (update, install) in [
            (Some(0.5), None),
            (None, Some(None)),
            (None, Some(Some(0.2))),
        ] {
            assert_eq!(prepare_stop(true, update, install, false), Some(Separate));
            assert_eq!(prepare_stop(false, update, install, false), None);
        }
        assert_eq!(prepare_stop(true, None, None, true), Some(Separate));
        assert_eq!(prepare_stop(true, None, None, false), Some(Inline));
    }

    #[test]
    fn a_pending_scan_delays_play_but_keeps_stop_available() {
        assert!(wait_for_mod_scan(false, true));
        assert!(!wait_for_mod_scan(true, true));
        assert!(!wait_for_mod_scan(false, false));
    }

    #[test]
    fn play_shows_one_ellipsis_while_reading_mods() {
        use crate::i18n::{tr_in, Language};

        for (language, expected) in [
            (Language::English, "Reading the mods…"),
            (Language::Russian, "Чтение модов…"),
        ] {
            let label = tr_in(language, MOD_SCAN_BUSY_LABEL);
            assert_eq!(play_busy_caption(label, None), expected);
        }
    }

    #[test]
    fn last_played_counts_hours_within_a_day_then_days() {
        let m = |min: u64| Duration::from_secs(min * 60);
        assert_eq!(since(m(0), 0, "2026-11-03"), "just now");
        assert_eq!(since(m(25), 0, "2026-11-03"), "25 min ago");
        assert_eq!(since(m(130), 0, "2026-11-03"), "2 hours ago");
        // Under 24 hours, even across midnight.
        assert_eq!(since(m(20 * 60), 1, "2026-11-02"), "20 hours ago");
        assert_eq!(since(m(30 * 60), 1, "2026-11-02"), "yesterday");
        assert_eq!(since(m(3 * 24 * 60), 3, "2026-10-31"), "Oct 31");
    }
}
