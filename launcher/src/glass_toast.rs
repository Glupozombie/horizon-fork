//! What the launcher just did, said for 4.2 s (the mockup's `say`): a small glass card at the
//! window's top right that fades away over its last second.
//!
//! Any handler can say something, even one with only `&mut App`: the line waits here and the
//! launcher's drain (every 80 ms) draws it, then lets it go.

use super::*;
use crate::glass_ui::{self as ui, white};
use horizon_theme::glass::ink;
use std::path::Path;
use std::sync::Mutex;

/// How long a line stays (`setTimeout(…, 4200)`).
const SHOWN: Duration = Duration::from_millis(4200);

/// How long a line takes to fade out once its time is up.
const LEAVE: Duration = horizon_theme::MOVE.duration();

/// The line, when it was said, and its number (a new one restarts the 4.2 s).
static LINE: Mutex<Option<(String, Instant, u64)>> = Mutex::new(None);

/// Says `text` now, in place of whatever was said before.
pub(super) fn say(text: impl Into<String>) {
    let mut line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    let n = line.as_ref().map_or(1, |l| l.2 + 1);
    *line = Some((text.into(), Instant::now(), n));
}

/// How long the line takes to fade away at the end of its time.
const FADE: Duration = Duration::from_millis(900);

/// The line still showing, its number, and how much of it is left to see (1, then down to 0
/// over the last [`FADE`]).
fn current() -> Option<(String, u64, f32)> {
    let mut line = LINE.lock().unwrap_or_else(|e| e.into_inner());
    if line
        .as_ref()
        .is_some_and(|l| l.1.elapsed() >= SHOWN + LEAVE)
    {
        *line = None;
    }
    line.as_ref().map(|l| {
        let left = SHOWN.saturating_sub(l.1.elapsed());
        let alpha = (left.as_secs_f32() / FADE.as_secs_f32()).clamp(0., 1.);
        (l.0.clone(), l.2, alpha)
    })
}

/// `/Users/me/x` as `~/x`, as the mockup writes folders.
pub(super) fn tilde(path: &Path) -> String {
    let shown = path.display().to_string();
    match std::env::var("HOME") {
        Ok(home) if !home.is_empty() && shown.starts_with(&home) => {
            format!("~{}", &shown[home.len()..])
        }
        _ => shown,
    }
}

/// Opens `path` in the system's file manager (or its app), and says so.
pub(super) fn open(cx: &mut App, path: &Path) {
    cx.open_with_system(path);
}

impl Launcher {
    /// From the drain: whether the line changed (a new one, or the last one gone).
    pub(super) fn toast_tick(&mut self) -> bool {
        // What a click did (a mod removed, a pack switched on...) shows in the list itself: the
        // line saying so is dropped (the mods' in [`Self::mods_message_tick`]). Errors stay where they are.
        fn take_ok<T>(note: &mut Option<Result<T, String>>) -> Option<T> {
            match note.take() {
                Some(Ok(v)) => Some(v),
                other => {
                    *note = other;
                    None
                }
            }
        }
        take_ok(&mut self.game_packs.note);
        take_ok(&mut self.world_packs.note);
        take_ok(&mut self.screenshots.note);
        take_ok(&mut self.worlds.done);
        self.servers.note = None;
        let line = current();
        let now = line.as_ref().map(|l| l.1);
        let changed = now != self.toast_seen;
        self.toast_seen = now;
        // While it fades, each drain draws it a little fainter.
        changed || line.is_some_and(|l| l.2 < 1.)
    }

    /// The toast: a small card that floats over every page and screen, then fades away.
    pub(super) fn toast_float(&self) -> Option<Div> {
        let t = self.theme;
        let (said, n, alpha) = current()?;
        let (toast, line) = if t.glass {
            let line = ui::text(13., FontWeight::NORMAL, ink::FULL).text_color(white(ink::FULL));
            (crate::glass::float(20.), line)
        } else {
            let toast = plate(&t).bg(t.page);
            (toast, text(theme::LABEL).text_color(t.ink))
        };
        Some(
            // The clean look: a small card at the top right, under the top bar, that fades out.
            div()
                .absolute()
                .top(px(72.))
                .right(px(24.))
                .max_w(px(420.))
                .opacity(alpha)
                .child(
                    toast
                        .shadow_lg()
                        .px(px(16.))
                        .py(px(12.))
                        .child(line.relative().child(said))
                        .with_animation(
                            ElementId::named_usize("toast", n as usize),
                            crate::motion::eased(crate::motion::POP),
                            |d, p| d.opacity(p).top(px(crate::motion::POP_RISE * (1. - p))),
                        ),
                ),
        )
    }
}
