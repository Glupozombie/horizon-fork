//! The glass look's frame (the mockup's `launcher-app.tsx`): the sidebar plate with the
//! instances, the launcher's update, Sculk's card, Discord and the links; the top bar with the
//! pages in a glass tab strip, the player, Microsoft sign-in and Settings; and the menus they open.
//! Dark appearance only for now (`docs/design-system.md`, "Glass").
use super::*;
use crate::glass_ui::{self as ui, white, Tone};
use gpui::{anchored, deferred, point};
use horizon_launcher::instances::{Icon, Instance, Kind as InstanceKind};
use horizon_theme::glass::{fill, ink, radius};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// What a sidebar row says of its instance's game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowPhase {
    Running,
    Starting,
}

/// The rail's distance from the window's edges (`m-3.5`).
pub const MARGIN: f32 = 14.;

/// What drifting particles (Taiga's snow, Hypr Neon's streaks, leaves, petals) keep clear of in a
/// window of `w` by `h`: the title and top bars, the rail, and the text. Home's hero text sits in
/// the left column and its tabs below it, so the sky drifts through the top right between them;
/// every other page is text from the top bar down.
pub fn keep_clear(w: f32, h: f32, home: bool) -> rain::Keep {
    const TOP: f32 = 32. + MARGIN + theme::TOPBAR;
    const HERO: f32 = 400.;
    const HERO_WIDTH: f32 = 640.;
    let left = MARGIN;
    let body = if home { HERO } else { TOP };
    rain::Keep([
        [0., 0., w, TOP],
        [0., 0., left, h],
        [left, TOP, HERO_WIDTH.min(w - left), (HERO - TOP).max(0.)],
        [left, body, w - left, (h - body).max(0.)],
        // The hero's right column: its version and What's new buttons, the invite-code field.
        [(w - 360.).max(left), TOP, 360., (HERO - TOP).max(0.)],
    ])
}

/// The ⋮ menu of a sidebar row while open: whose, and whether Delete… was pressed once.
#[derive(Clone, Default)]
pub struct RowMenu {
    pub open: Option<(String, bool)>,
    /// Where a press outside the open menu went down and whose menu it closed, so the
    /// row that press lands on can tell a toggle from a move to that row.
    pub closed_at: Option<(Point<Pixels>, String)>,
    /// Where each row was drawn last, by instance id: the menu opens beside its row.
    pub rows: Rc<RefCell<HashMap<String, Bounds<Pixels>>>>,
}

impl Launcher {
    /// An instance's icon (`InstanceIcon`), `size` square with no frame: Horizon's mark tile for
    /// Horizon's own instance; else its picture or the block chosen for it, round at 26 %; else
    /// its loader's or Minecraft's mark; else its initial on its colour (the accent when none was
    /// chosen), as `ColorTile` draws it.
    pub(super) fn glass_instance_icon(&mut self, i: &Instance, size: f32) -> AnyElement {
        if i.kind == InstanceKind::Default && i.icon.is_none() {
            return self.horizon_mark(size);
        }
        if let Some(picture) = self.instance_picture(i, size) {
            return instance_icons::centred(picture, size, self.scale).into_any_element();
        }
        let r = px((size * 0.26).round());
        let mut colour = self.look.accent;
        match &i.icon {
            Some(Icon::Colour(hex)) => {
                colour = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(colour);
            }
            Some(Icon::Texture(name)) => {
                if let Some(image) = self.texture_image(name, size) {
                    return gpui::img(image)
                        .flex_none()
                        .size(px(size))
                        .rounded(r)
                        .into_any_element();
                }
            }
            // A Horizon instance with no icon of its own: its initial on a colour of the
            // picker's, the same each time for the same instance, so several read apart on
            // the rail. Java and modded ones keep their game's or loader's mark.
            None if i.java.is_none() && i.kind != InstanceKind::Port => {
                let hash =
                    i.id.bytes()
                        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
                let colours = crate::glass_instance::COLOURS;
                colour = colours[hash as usize % colours.len()];
            }
            None => {
                if let Some(mark) = self.instance_mark(i, size) {
                    return instance_icons::centred(mark, size, self.scale).into_any_element();
                }
            }
        }
        // Bricolage at the optical size a browser would pick for the letter.
        let letter = (size * 0.46).round();
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(px(size))
            .rounded(r)
            .bg(ui::color(colour))
            .font_family(if letter >= 40. {
                horizon_theme::glass::DISPLAY_FONT
            } else {
                horizon_theme::glass::HEADING_FONT
            })
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(letter))
            .line_height(px(letter))
            .text_color(gpui::white())
            .child(instances_page::initial(&i.name))
            .into_any_element()
    }

    /// The glass top bar: Horizon's mark, the pages, then search (the palette), Settings and the
    /// player.
    pub(super) fn glass_topbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = self.theme;
        let compact = false;
        // The clean look: search is a quiet icon (Ctrl K opens it too).
        let search_compact = true;
        // Near the window's smallest width (960) the page tabs need all the room: the player is
        // only a face and Sign in only its logo, each with a tooltip.
        let tight = crate::glass_smp::topbar_tight(
            self.window_width,
            self.official_smp_address().is_some(),
        );
        // Horizon's mark and name: the clean look has no edition switch, Horizon is the edition.
        let mark = div()
            .id("topbar-home")
            .flex()
            .flex_none()
            .items_center()
            .gap(px(10.))
            .pl(px(6.))
            .pr(px(10.))
            .cursor_pointer()
            .child(self.horizon_mark(26.))
            .when(!compact, |d| {
                d.child(
                    ui::text(17., FontWeight::SEMIBOLD, ink::FULL)
                        .font_family(horizon_theme::glass::DISPLAY_FONT)
                        .child("Horizon"),
                )
            })
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.go(Page::Play);
                cx.notify();
            }));
        let mut tabs = div()
            .flex()
            .items_center()
            .gap(px(if compact { 2. } else { 4. }))
            .min_w_0();
        for (page, label, _) in Page::in_top_bar(self.wardrobe_shown()) {
            // The Shop opens from the Wardrobe, so the Wardrobe's tab stays lit in it.
            let lit = self.page == page || (page == Page::Wardrobe && self.page == Page::Shop);
            let mut item = ui::nav_tab(format!("nav-{label}"), tr(label), lit, &t);
            if compact {
                item = item.px(px(8.));
            }
            tabs = tabs.child(
                item.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.go(page);
                    cx.notify();
                })),
            );
        }
        let performance = self.settings.performance();
        let strip = self.nav_strip.render(tabs, &t, performance, window);

        let (name, _) = self.who_plays();
        let face = self.accounts.selected().map(|a| a.uuid.clone());
        let open = self.account_menu;
        // Signed out, the chip is only the face: the Sign in with Microsoft button beside it
        // says it once, and the page tabs keep their room.
        let signed_in = face.is_some() && !tight;
        let chip =
            div()
                .id("account")
                .relative()
                .when(tight, |d| d.tooltip(ui::tip(name.clone())))
                .flex()
                .items_center()
                .gap(px(10.))
                .h(px(40.))
                .pl(px(8.))
                .pr(px(12.))
                .rounded(px(radius::ROW))
                .when(open, |d| d.bg(white(fill::ACTIVE)))
                .when(!open, |d| d.hover(|s| s.bg(white(fill::ROW_HOVER))))
                .cursor_pointer()
                .child(
                    div().size(px(26.)).rounded(px(7.)).overflow_hidden().child(
                        self.profile_heads
                            .draw(face.as_deref(), 26., self.scale, &t),
                    ),
                )
                .children(signed_in.then(|| {
                    div()
                        .flex()
                        .flex_col()
                        .max_w(px(if compact { 100. } else { 150. }))
                        .child(
                            ui::text(14., FontWeight::SEMIBOLD, ink::FULL)
                                .line_height(px(17.))
                                .truncate()
                                .child(name),
                        )
                }))
                .child(
                    ui::icon("arrow-down-01", 16., white(ink::FAINT))
                        .ml(px(4.))
                        .with_transformation(gpui::Transformation::rotate(gpui::radians(
                            if open { std::f32::consts::PI } else { 0. },
                        ))),
                )
                .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                    if this.closed_by_this_press(event) {
                        return;
                    }
                    this.account_menu = !this.account_menu;
                    if this.account_menu {
                        this.accounts = Accounts::load();
                        this.load_profile_heads();
                    }
                    cx.notify();
                }));
        let account = div()
            .relative()
            .child(keyboard(chip, &t))
            .children(self.glass_account_menu(cx));

        // Signing in with Microsoft, while nobody is: the mockup's button.
        let sign_in = self.accounts.selected().is_none().then(|| {
            keyboard(
                div()
                    .id("topbar-sign-in")
                    .relative()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .h(px(40.))
                    .px(px(if tight { 14. } else { 16. }))
                    .rounded(px(radius::ROW))
                    .bg(white(fill::BUTTON))
                    .hover(|s| s.bg(white(fill::BUTTON_HOVER)))
                    .cursor_pointer()
                    .child(microsoft::logo(16.))
                    .when(!tight, |d| {
                        d.child(
                            ui::text(14., FontWeight::MEDIUM, ink::FULL)
                                .child(tr("Sign in with Microsoft")),
                        )
                    })
                    .when(tight, |d| d.tooltip(ui::tip(tr("Sign in with Microsoft"))))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.start_sign_in();
                        cx.notify();
                    })),
                &t,
            )
        });
        // Subtle Sponsor link in the top bar so it stays accessible without cluttering Versions.
        let sponsor = (!self.links.sponsor.is_empty()).then(|| {
            let url = self.links.sponsor.clone();
            let sp_id = SharedString::from("topbar-sponsor");
            keyboard(
                track_hover(
                    div()
                        .id(sp_id.clone())
                        .relative()
                        .flex()
                        .flex_none()
                        .items_center()
                        .justify_center()
                        .gap(px(7.))
                        .h(px(38.))
                        .when(compact, |d| d.w(px(38.)))
                        .when(!compact, |d| d.px(px(12.)))
                        .rounded(px(radius::CONTROL))
                        .bg(white(fill::ROW_HOVER))
                        .cursor_pointer()
                        .child(ui::hover_edge(&sp_id, radius::CONTROL, fill::HOVER, false))
                        .child(ui::icon("favourite", 15., white(ink::SOFT)).relative())
                        .when(!compact, |d| {
                            d.child(
                                ui::text(13.5, FontWeight::MEDIUM, ink::STRONG)
                                    .relative()
                                    .child(tr("Sponsor")),
                            )
                        })
                        .when(compact, |d| d.tooltip(ui::tip(tr("Sponsor"))))
                        .on_click(move |_, _, cx| cx.open_url(&url)),
                    sp_id,
                ),
                &t,
            )
        });
        // Search: the palette (⌘K or Ctrl+K anywhere), as a field-shaped button.
        let sid = SharedString::from("topbar-search");
        let key: &str = if cfg!(target_os = "macos") {
            "⌘K"
        } else {
            tr("Ctrl K")
        };
        let search = keyboard(
            track_hover(
                div()
                    .id(sid.clone())
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(10.))
                    .h(px(40.))
                    .w(px(if search_compact { 40. } else { 200. }))
                    .when(search_compact, |d| d.justify_center())
                    .when(!search_compact, |d| d.px(px(12.)))
                    .rounded(px(radius::CONTROL))
                    .border_1()
                    .border_color(white(ui::edge::REST))
                    .cursor_pointer()
                    .child(ui::hover_edge(&sid, radius::CONTROL, fill::HOVER, true))
                    .child(ui::icon("search-01", 16., white(ink::QUIET)).relative())
                    .when(!search_compact, |d| {
                        d.child(
                            ui::text(13.5, FontWeight::NORMAL, ink::QUIET)
                                .relative()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .child(tr("Search…")),
                        )
                        .child(
                            ui::text(11.5, FontWeight::MEDIUM, ink::DIM)
                                .relative()
                                .flex()
                                .flex_none()
                                .items_center()
                                .h(px(20.))
                                .px(px(6.))
                                .rounded(px(5.))
                                .border_1()
                                .border_color(white(ui::edge::REST))
                                .child(key.to_string()),
                        )
                    })
                    .when(search_compact, |d| d.tooltip(ui::tip(tr("Search…"))))
                    .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                        this.palette_toggle(window, cx);
                        cx.notify();
                    })),
                sid,
            ),
            &t,
        );
        let smp_pill = self.glass_smp_topbar_pill(cx);
        // The build log isn't a top-bar button: it pushed the pages off the bar during a build.
        // It opens from the build card and from each mod's menu.
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.))
            .h(px(64.))
            .pl(px(theme::PAGE_GUTTER - 6.))
            .pr(px(theme::PAGE_GUTTER - 8.))
            // Three columns: the mark, the pages in the middle of the window, the player's side.
            // The outer two share what is left equally, so the pages stay centred.
            .child(div().flex().flex_1().min_w_0().child(mark))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .max_w(px(640.))
                    .min_w_0()
                    .child(strip),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .justify_end()
                    .items_center()
                    .gap(px(8.))
                    .children(smp_pill)
                    .children(sponsor)
                    .child(search)
                    .child(self.topbar_settings(cx))
                    .child(account)
                    .children(sign_in),
            )
    }

    /// Settings in the top bar (the rail that held it is gone), with a dot while the launcher's
    /// own update waits.
    fn topbar_settings(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let soft = self.look.accent_soft;
        let updating = match self.self_update {
            SelfUpdate::Downloading(..) | SelfUpdate::Ready(_) => true,
            SelfUpdate::Stuck(_) => !self.self_update_hidden,
            _ => false,
        };
        div()
            .relative()
            .child(
                ui::icon_button(
                    "topbar-settings",
                    "sliders-horizontal",
                    40.,
                    19.,
                    radius::ROW,
                    self.page == Page::Settings,
                    &t,
                )
                .tooltip(ui::tip(tr("Settings")))
                .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                    if this.page == Page::Settings {
                        this.go(this.behind);
                    } else {
                        this.go(Page::Settings);
                    }
                    cx.notify();
                })),
            )
            .when(updating, |d| {
                d.child(
                    div()
                        .absolute()
                        .top(px(8.))
                        .right(px(8.))
                        .child(ui::dot(Tone::Accent(soft))),
                )
            })
    }

    /// The menu under the player (`Switch player`): everyone who can play, then Manage accounts.
    fn glass_account_menu(&self, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.account_menu {
            return None;
        }
        let t = self.theme;
        let soft = self.look.accent_soft;
        let now = self.accounts.selected().map(|a| a.uuid.clone());
        let mut menu = ui::popover(250.)
            .id("account-menu")
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.account_menu = false;
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }));
        for (i, row) in self.players().into_iter().enumerate() {
            let chosen = Some(&row.uuid) == now.as_ref();
            let who = row.uuid;
            let id = SharedString::from(format!("account-pick-{i}"));
            menu = menu.child(keyboard(
                track_hover(
                    div()
                        .id(id.clone())
                        .relative()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .h(px(48.))
                        .px(px(10.))
                        .rounded(px(radius::CONTROL))
                        .cursor_pointer()
                        .child(hover_layer(&id, white(0.07), radius::CONTROL, 0.))
                        .child(
                            div()
                                .relative()
                                .size(px(30.))
                                .rounded(px(8.))
                                .overflow_hidden()
                                .child(self.profile_heads.draw(
                                    Some(who.as_str()),
                                    30.,
                                    self.scale,
                                    &t,
                                )),
                        )
                        .child(
                            div()
                                .relative()
                                .flex()
                                .flex_col()
                                .flex_1()
                                .min_w_0()
                                .child(
                                    ui::text(14., FontWeight::MEDIUM, ink::FULL)
                                        .truncate()
                                        .child(row.name),
                                )
                                .child(
                                    ui::text(12., FontWeight::NORMAL, ink::FAINT)
                                        .when(row.needs_sign_in, |d| d.text_color(ui::warn()))
                                        .truncate()
                                        .child(row.subtitle),
                                ),
                        )
                        .when(chosen, |d| {
                            d.child(ui::icon("tick-02", 16., ui::color(soft)).relative())
                        })
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.play_as(&who);
                            cx.notify();
                        })),
                    id,
                ),
                &t,
            ));
        }
        menu = menu.child(div().mt(px(4.)).child(
            ui::menu_row("account-manage", "user", tr("Manage accounts"), false, &t).on_click(
                cx.listener(|this, _: &ClickEvent, _, cx| {
                    this.account_menu = false;
                    this.go(Page::Settings);
                    cx.notify();
                }),
            ),
        ));
        Some(deferred(
            div().absolute().top(px(52.)).right_0().child(menu),
        ))
    }

    /// The ⋮ menu of a sidebar row, beside it: Edit…, Duplicate…, Open folder, Export…,
    /// launch settings, the desktop shortcut, then Delete… (asked twice). Each acts on that instance.
    pub(super) fn row_menu(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (id, confirm) = self.row_menu.open.clone()?;
        let Some(instance) = self.instances.list.iter().find(|i| i.id == id).cloned() else {
            self.row_menu.open = None;
            return None;
        };
        let row = self.row_menu.rows.borrow().get(&id).copied()?;
        let t = self.theme;
        let viewport = window.viewport_size();
        let height = f32::from(viewport.height);
        // The mockup's `rect.right + 12`, `min(rect.top - 8, innerHeight - 330)`: its ⋮ button
        // ends 6 px inside the row and sits in the row's middle.
        let x = f32::from(row.origin.x + row.size.width) - 6. + 12.;
        let button_top = f32::from(row.origin.y) + (f32::from(row.size.height) - 32.) / 2.;
        let y = (button_top - 8.).min(height - 330.).max(8.);
        let item = |key: &'static str, icon: &'static str, label: String| {
            ui::menu_row(format!("row-menu-{key}"), icon, label, false, &t)
        };
        let pick = |this: &mut Launcher, i: &Instance| {
            this.row_menu.open = None;
            this.select_instance(i);
            this.go(Page::Play);
        };
        let (edit, copy, export, launch, shortcut) = (
            instance.clone(),
            instance.clone(),
            instance.clone(),
            instance.clone(),
            instance.clone(),
        );
        let home = instance.home.clone();
        let labels = [
            tr("Edit…"),
            tr("Duplicate…"),
            tr("Open folder"),
            tr("Export…"),
            tr("Launch…"),
            if self.has_shortcut(&instance.id) {
                tr("Remove the desktop shortcut")
            } else {
                tr("Create a desktop shortcut")
            },
            if confirm {
                tr("Click again to delete")
            } else {
                tr("Delete…")
            },
        ];
        let [edit_label, copy_label, folder_label, export_label, launch_label, shortcut_label, delete_label] =
            labels;
        let viewport_width = f32::from(viewport.width);
        let width = ui::menu_content_width(window, &labels)
            .max(250.)
            .min((viewport_width - 16.).max(0.));
        let x = x.min(viewport_width - width - 8.).max(8.);
        let mut menu = ui::popover(width)
            .id("row-menu")
            .occlude()
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.row_menu.closed_at = this
                    .row_menu
                    .open
                    .take()
                    .map(|(owner, _)| (event.position, owner));
                this.menu_closed_at = Some(event.position);
                cx.notify();
            }))
            .child(
                item("edit", "pencil-edit-02", edit_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        this.row_menu.open = None;
                        this.open_instance_sheet(edit.clone(), glass_sheet::SheetTab::General);
                        cx.notify();
                    },
                )),
            )
            .child(
                item("duplicate", "copy-01", copy_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        pick(this, &copy);
                        this.start_copy();
                        cx.notify();
                    },
                )),
            )
            .child(
                item("folder", "folder-01", folder_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        this.row_menu.open = None;
                        let _ = std::fs::create_dir_all(&home);
                        crate::glass_toast::open(cx, &home);
                        cx.notify();
                    },
                )),
            )
            .child(
                item("export", "upload-04", export_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        pick(this, &export);
                        this.open_instance_sheet(export.clone(), glass_sheet::SheetTab::Storage);
                        cx.notify();
                    },
                )),
            )
            .child(
                item("launch", "sliders-horizontal", launch_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        pick(this, &launch);
                        this.open_instance_sheet(launch.clone(), glass_sheet::SheetTab::Launch);
                        cx.notify();
                    },
                )),
            )
            .child(
                item("shortcut", "link-01", shortcut_label.into()).on_click(cx.listener(
                    move |this, _: &ClickEvent, _, cx| {
                        this.row_menu.open = None;
                        this.toggle_shortcut(shortcut.id.clone(), shortcut.name.clone());
                        cx.notify();
                    },
                )),
            );
        // Horizon's own instance can't be deleted, nor one while a game runs.
        let can_delete = instance.kind != InstanceKind::Default
            && self.client.is_none()
            && self.starting_client.is_none();
        let gone = instance.id.clone();
        let delete = ui::menu_row("row-menu-delete", "delete-02", delete_label, true, &t);
        let delete = if can_delete {
            delete.on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                if let Some((_, confirm)) = this.row_menu.open.as_mut().filter(|(_, c)| !*c) {
                    *confirm = true;
                } else {
                    this.row_menu.open = None;
                    this.delete_instance(&gone);
                }
                cx.notify();
            }))
        } else {
            delete.opacity(0.4).cursor_default()
        };
        menu = menu.child(div().mt(px(4.)).child(delete));
        Some(
            deferred(anchored().position(point(px(x), px(y))).child(menu))
                .with_priority(1)
                .into_any_element(),
        )
    }
}
