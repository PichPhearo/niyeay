//! The two forms of the floating window: an icon, and the small typing box that
//! opens from it.
//!
//! It is one window in two forms, so the text stays. The icon stays visible beside the open box. Both forms have the
//! same window size: the page can then animate between them, and `click_area`
//! lets clicks beside them through.

use std::{
    ops::RangeInclusive,
    sync::{Mutex, MutexGuard, PoisonError},
};

use serde::Serialize;
use tauri::{
    Emitter, LogicalPosition, LogicalSize, LogicalUnit, Manager, PhysicalPosition, PhysicalRect,
    PhysicalSize, State, WebviewWindow,
};

use crate::{click_area, insertion, saved_place, voice::Voice};

// Both have a see-through edge of 10 pixels for the shadow, which the page draws.
const ICON_SIZE: LogicalSize<f64> = LogicalSize::new(60.0, 60.0);
const BOX_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 240.0);
/// The box above or below the icon. Their see-through edges overlap. Keep in step
/// with `tauri.conf.json`.
const WINDOW_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 290.0);
/// Space between the icon and the edges of the screen at first.
const MARGIN: f64 = 8.0;
/// Windows makes texts at most 2.25 times larger. Anything far beyond is a mistake.
const ENLARGEMENTS: RangeInclusive<f64> = 0.5..=4.0;
/// Sent to the page with a `WindowState`.
const CHANGED: &str = "window-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    #[default]
    Icon,
    Box,
}

/// The corner of the window where the icon is. The box opens away from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
pub struct Corner {
    right: bool,
    bottom: bool,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct WindowState {
    form: Form,
    corner: Corner,
}

#[derive(Default)]
pub struct WindowMode(Mutex<Mode>);

struct Mode {
    form: Form,
    /// How much larger the page is than the scale of the screen makes it. The
    /// setting "Text size" of Windows can do that.
    enlargement: f64,
    /// Where the icon is, or will be when the box closes.
    icon: Option<PhysicalPosition<i32>>,
    corner: Corner,
}

impl Default for Mode {
    fn default() -> Self {
        Self {
            form: Form::default(),
            enlargement: 1.0,
            icon: None,
            corner: Corner::default(),
        }
    }
}

impl WindowMode {
    fn lock(&self) -> MutexGuard<'_, Mode> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Mode {
    fn state(&self) -> WindowState {
        WindowState {
            form: self.form,
            corner: self.corner,
        }
    }
}

#[tauri::command]
pub fn window_state(mode: State<'_, WindowMode>) -> WindowState {
    mode.lock().state()
}

/// The page calls this after it has shown the box shrinking.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn show_icon(window: WebviewWindow) -> Result<(), String> {
    change(&window, Form::Icon)
}

/// The page calls this at the start and when its size or scale changes. `scale`
/// is the number of real pixels for one pixel of the page. Without the right one,
/// a part of the box would be cut off.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn set_page_scale(scale: f64, window: WebviewWindow) -> Result<(), String> {
    let mode = window.state::<WindowMode>();
    let mut mode = mode.lock();
    let fit = |mode: &mut Mode| {
        let screen_scale = window.scale_factor()?;
        let enlargement = enlargement(scale, screen_scale);
        if (enlargement - mode.enlargement).abs() < 0.01 {
            // The screen may have another scale now.
            let sizes = sizes(screen_scale * mode.enlargement);
            return limit_clicks(&window, mode.form, mode.corner, sizes);
        }
        remember_icon(&window, mode)?;
        mode.enlargement = enlargement;
        arrange(&window, mode, mode.form)?;
        window.emit(CHANGED, mode.state())
    };
    fit(&mut mode).map_err(|error| error.to_string())
}

/// Moves the icon to the mouse, together with the box if it is open. `grab` is
/// the point of the window that the user holds.
///
/// Windows cannot drag a window that refuses the focus, so the page calls this
/// for every movement.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn move_icon(grab: LogicalPosition<f64>, window: WebviewWindow) -> Result<(), String> {
    let enlargement = window.state::<WindowMode>().lock().enlargement;
    let move_to_mouse = || {
        let mouse = window.cursor_position()?;
        let grab: PhysicalPosition<f64> = grab.to_physical(window.scale_factor()? * enlargement);
        window.set_position(PhysicalPosition::new(mouse.x - grab.x, mouse.y - grab.y))
    };
    move_to_mouse().map_err(|error: tauri::Error| error.to_string())
}

/// The user let go of the icon.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn drop_icon(window: WebviewWindow) -> Result<(), String> {
    let mode = window.state::<WindowMode>();
    let mut mode = mode.lock();
    let settle = |mode: &mut Mode| {
        remember_icon(&window, mode)?;
        arrange(&window, mode, mode.form)?;
        window.emit(CHANGED, mode.state())
    };
    settle(&mut mode).map_err(|error| error.to_string())?;
    // On macOS, holding the icon took the focus from the other program.
    if cfg!(target_os = "macos") && mode.form == Form::Icon {
        insertion::go_back(&window);
    }
    Ok(())
}

/// Lets the mouse move the box, which has no title bar.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn drag_box(window: WebviewWindow) -> Result<(), String> {
    window.start_dragging().map_err(|error| error.to_string())
}

/// Shows Niyeay as the icon where it was last time. The window starts hidden.
pub fn start_as_icon(window: &WebviewWindow) -> Result<(), String> {
    let start = || {
        click_area::prepare(window)?;
        let mode = window.state::<WindowMode>();
        let mut mode = mode.lock();
        mode.icon = saved_place::load(window.app_handle());
        arrange(window, &mut mode, Form::Icon)?;
        window.emit(CHANGED, mode.state())
    };
    let started = start().map_err(|error| error.to_string());
    // Without this, a failure would leave Niyeay running but invisible.
    window.show().map_err(|error| error.to_string())?;
    started
}

/// Hides the window. Its text stays.
pub fn hide(window: &WebviewWindow) -> Result<(), String> {
    window.state::<Voice>().cancel(window.label());
    window.hide().map_err(|error| error.to_string())?;
    change(window, Form::Icon)
}

/// Hides the window, or shows it as the icon if it is hidden.
pub fn toggle(window: &WebviewWindow) -> Result<(), String> {
    if window.is_visible().map_err(|error| error.to_string())? {
        return hide(window);
    }
    change(window, Form::Icon)?;
    window.show().map_err(|error| error.to_string())
}

/// Call this on the thread that owns the window.
pub fn change(window: &WebviewWindow, form: Form) -> Result<(), String> {
    let describe = |error| format!("The window could not be changed: {error}");
    let mode = window.state::<WindowMode>();
    let mut mode = mode.lock();
    if mode.form != form {
        remember_icon(window, &mut mode).map_err(describe)?;
        arrange(window, &mut mode, form).map_err(describe)?;
        mode.form = form;
        // The microphone must never stay on without its stop button.
        if form == Form::Icon {
            window.state::<Voice>().cancel(window.label());
        }
    }
    // Also without a change: the page may be in the middle of an animation.
    window.emit(CHANGED, mode.state()).map_err(describe)
}

/// The user may have moved the window.
fn remember_icon(window: &WebviewWindow, mode: &mut Mode) -> tauri::Result<()> {
    let window_position = window.outer_position()?;
    let scale = window.scale_factor()? * mode.enlargement;
    let sizes = sizes(scale);
    let offset = icon_offset(mode.corner, sizes);
    let (start, _) = shown(mode.form, mode.corner, sizes);
    mode.icon = Some(PhysicalPosition::new(
        window_position.x + offset.x - start.x,
        window_position.y + offset.y - start.y,
    ));
    Ok(())
}

/// The part of the space for icon and box that the window covers. On Windows it is
/// always everything, because a window cannot change its size smoothly there, and
/// `click_area` lets the clicks beside the icon through. macOS cannot do that, so the
/// window is only as large as the icon.
fn shown(form: Form, corner: Corner, sizes: Sizes) -> (PhysicalPosition<i32>, PhysicalSize<u32>) {
    if cfg!(target_os = "macos") && form == Form::Icon {
        (icon_offset(corner, sizes), sizes.icon)
    } else {
        (PhysicalPosition::new(0, 0), sizes.whole)
    }
}

/// Prepares the window for the icon or the box.
fn arrange(window: &WebviewWindow, mode: &mut Mode, form: Form) -> tauri::Result<()> {
    let (area, scale) = screen_of(window, mode.icon)?;
    let sizes = sizes(scale * mode.enlargement);
    let icon = match mode.icon {
        Some(icon) => keep_inside(area, icon, sizes.icon),
        None => {
            let margin = LogicalUnit::new(MARGIN).to_physical::<i32>(scale).0;
            bottom_right(area, sizes.icon, margin)
        }
    };
    let corner = choose_corner(area, icon, sizes, mode.corner);
    let offset = icon_offset(corner, sizes);
    let (start, size) = shown(form, corner, sizes);
    let position = PhysicalPosition::new(icon.x - offset.x + start.x, icon.y - offset.y + start.y);

    // First, so that the icon is not seen in its old corner.
    limit_clicks(window, form, corner, sizes)?;
    if window.outer_position()? != position || window.inner_size()? != size {
        place(window, position, size)?;
    }
    // Clicking the icon must not take the focus from the other program. On macOS the
    // click always does, and then the main window would get it instead.
    window.set_focusable(form == Form::Box || cfg!(target_os = "macos"))?;

    if form == Form::Icon {
        saved_place::save(window.app_handle(), icon);
    }
    mode.icon = Some(icon);
    mode.corner = corner;
    Ok(())
}

/// Lets clicks through beside the icon and the open box. What is outside of
/// them is not visible either.
fn limit_clicks(
    window: &WebviewWindow,
    form: Form,
    corner: Corner,
    sizes: Sizes,
) -> tauri::Result<()> {
    let icon_area = (icon_offset(corner, sizes), sizes.icon.cast());
    let box_area = (box_offset(corner, sizes), sizes.typing_box.cast());
    match form {
        Form::Icon => click_area::limit(window, &[icon_area]),
        Form::Box => click_area::limit(window, &[icon_area, box_area]),
    }
}

fn place(
    window: &WebviewWindow,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> tauri::Result<()> {
    // The position first and last: another screen can have another scale.
    window.set_position(position)?;
    window.set_size(size)?;
    window.set_position(position)
}

/// The sizes of the icon, the box and the window with both, in pixels.
#[derive(Debug, Clone, Copy)]
struct Sizes {
    icon: PhysicalSize<u32>,
    typing_box: PhysicalSize<u32>,
    whole: PhysicalSize<u32>,
}

fn sizes(scale: f64) -> Sizes {
    Sizes {
        icon: ICON_SIZE.to_physical(scale),
        typing_box: BOX_SIZE.to_physical(scale),
        whole: WINDOW_SIZE.to_physical(scale),
    }
}

/// How much larger the page is than the screen makes it.
fn enlargement(page_scale: f64, screen_scale: f64) -> f64 {
    let enlargement = page_scale / screen_scale;
    if ENLARGEMENTS.contains(&enlargement) {
        enlargement
    } else {
        1.0
    }
}

/// Where the icon is inside the window.
fn icon_offset(corner: Corner, Sizes { icon, whole, .. }: Sizes) -> PhysicalPosition<i32> {
    let along = |at_end: bool, icon: u32, whole: u32| {
        if at_end {
            as_i32(whole) - as_i32(icon)
        } else {
            0
        }
    };
    PhysicalPosition::new(
        along(corner.right, icon.width, whole.width),
        along(corner.bottom, icon.height, whole.height),
    )
}

/// Where the box is inside the window: at the end without the icon.
fn box_offset(
    corner: Corner,
    Sizes {
        typing_box, whole, ..
    }: Sizes,
) -> PhysicalPosition<i32> {
    let free = as_i32(whole.height) - as_i32(typing_box.height);
    PhysicalPosition::new(0, if corner.bottom { 0 } else { free })
}

/// Keeps the corner while the box still fits on the screen. Otherwise the box
/// opens towards the middle.
fn choose_corner(
    area: PhysicalRect<i32, u32>,
    icon: PhysicalPosition<i32>,
    Sizes {
        icon: size, whole, ..
    }: Sizes,
    current: Corner,
) -> Corner {
    let along = |start: i32, length: u32, icon: i32, size: u32, whole: u32, at_end: bool| {
        let (end, icon_end) = (start + as_i32(length), icon + as_i32(size));
        let fits = if at_end {
            icon_end - as_i32(whole) >= start
        } else {
            icon + as_i32(whole) <= end
        };
        if fits {
            at_end
        } else {
            i64::from(icon) + i64::from(icon_end) > i64::from(start) + i64::from(end)
        }
    };
    let (from, screen) = (area.position, area.size);
    Corner {
        right: along(
            from.x,
            screen.width,
            icon.x,
            size.width,
            whole.width,
            current.right,
        ),
        bottom: along(
            from.y,
            screen.height,
            icon.y,
            size.height,
            whole.height,
            current.bottom,
        ),
    }
}

/// The screen with the icon: the part that the taskbar leaves free, and the
/// scale. Uses the screen of the window if the icon is on none.
fn screen_of(
    window: &WebviewWindow,
    icon: Option<PhysicalPosition<i32>>,
) -> tauri::Result<(PhysicalRect<i32, u32>, f64)> {
    let mut monitor = None;
    if let Some(icon) = icon {
        monitor = window.monitor_from_point(icon.x.into(), icon.y.into())?;
    }
    if monitor.is_none() {
        monitor = window.current_monitor()?;
    }
    if monitor.is_none() {
        monitor = window.primary_monitor()?;
    }
    monitor
        .map(|monitor| (*monitor.work_area(), monitor.scale_factor()))
        .ok_or(tauri::Error::WindowNotFound)
}

/// The position that puts a window in the bottom right corner of `area`, but
/// never beyond its top left corner.
fn bottom_right(
    area: PhysicalRect<i32, u32>,
    window: PhysicalSize<u32>,
    margin: i32,
) -> PhysicalPosition<i32> {
    let along = |start: i32, length: u32, needed: u32| {
        let free = i32::try_from(length.saturating_sub(needed)).unwrap_or(i32::MAX);
        start.saturating_add(free.saturating_sub(margin).max(0))
    };
    PhysicalPosition::new(
        along(area.position.x, area.size.width, window.width),
        along(area.position.y, area.size.height, window.height),
    )
}

fn keep_inside(
    area: PhysicalRect<i32, u32>,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let along = |start: i32, length: u32, position: i32, needed: u32| {
        let last = start + as_i32(length.saturating_sub(needed));
        position.clamp(start, last)
    };
    PhysicalPosition::new(
        along(area.position.x, area.size.width, position.x, size.width),
        along(area.position.y, area.size.height, position.y, size.height),
    )
}

fn as_i32(length: u32) -> i32 {
    i32::try_from(length).unwrap_or(i32::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: Sizes = Sizes {
        icon: PhysicalSize::new(50, 50),
        typing_box: PhysicalSize::new(300, 160),
        whole: PhysicalSize::new(300, 200),
    };

    fn corner(right: bool, bottom: bool) -> Corner {
        Corner { right, bottom }
    }

    fn area(x: i32, y: i32, width: u32, height: u32) -> PhysicalRect<i32, u32> {
        PhysicalRect {
            position: PhysicalPosition::new(x, y),
            size: PhysicalSize::new(width, height),
        }
    }

    #[test]
    fn a_larger_text_size_of_windows_makes_the_page_larger() {
        let is = |page, screen, expected: f64| {
            (enlargement(page, screen) - expected).abs() < f64::EPSILON
        };
        assert!(is(1.25, 1.25, 1.0));
        assert!(is(1.5, 1.25, 1.2));
        for nonsense in [0.0, -1.0, 100.0, f64::NAN, f64::INFINITY] {
            assert!(is(nonsense, 1.25, 1.0), "{nonsense}");
        }
    }

    #[test]
    fn floats_in_the_bottom_right_corner() {
        let position = bottom_right(area(0, 0, 1920, 1040), PhysicalSize::new(440, 380), 16);
        assert_eq!(position, PhysicalPosition::new(1464, 644));
    }

    #[test]
    fn floats_on_a_screen_to_the_left() {
        let position = bottom_right(area(-1280, 40, 1280, 984), PhysicalSize::new(440, 380), 16);
        assert_eq!(position, PhysicalPosition::new(-456, 628));
    }

    #[test]
    fn stays_inside_a_screen_that_is_too_small() {
        let position = bottom_right(area(10, 20, 400, 300), PhysicalSize::new(440, 380), 16);
        assert_eq!(position, PhysicalPosition::new(10, 20));
    }

    #[test]
    fn the_box_opens_towards_the_middle() {
        let choose = |x, y, current| {
            choose_corner(
                area(0, 0, 1000, 800),
                PhysicalPosition::new(x, y),
                SIZES,
                current,
            )
        };
        let (top_left, bottom_right) = (corner(false, false), corner(true, true));
        assert_eq!(choose(10, 10, bottom_right), top_left);
        assert_eq!(choose(940, 740, top_left), bottom_right);
        assert_eq!(choose(940, 10, top_left), corner(true, false));
        assert_eq!(choose(10, 740, top_left), corner(false, true));
    }

    #[test]
    fn the_corner_stays_while_the_box_fits() {
        let screen = area(-1000, 0, 1000, 800);
        for current in [
            corner(false, false),
            corner(true, true),
            corner(true, false),
        ] {
            let icon = PhysicalPosition::new(-500, 400);
            assert_eq!(choose_corner(screen, icon, SIZES, current), current);
        }
    }

    #[test]
    fn the_icon_is_in_its_corner_of_the_window() {
        assert_eq!(
            icon_offset(corner(false, false), SIZES),
            PhysicalPosition::new(0, 0)
        );
        assert_eq!(
            icon_offset(corner(true, true), SIZES),
            PhysicalPosition::new(250, 150)
        );
    }

    #[test]
    fn the_box_is_above_or_below_the_icon() {
        let above = box_offset(corner(true, true), SIZES);
        assert_eq!(above, PhysicalPosition::new(0, 0));
        let below = box_offset(corner(true, false), SIZES);
        assert_eq!(below, PhysicalPosition::new(0, 40));
    }

    #[test]
    fn windows_come_back_onto_the_screen() {
        let screen = area(0, 0, 1000, 800);
        let inside = |x, y| keep_inside(screen, PhysicalPosition::new(x, y), SIZES.icon);
        assert_eq!(inside(-30, 900), PhysicalPosition::new(0, 750));
        assert_eq!(inside(400, 300), PhysicalPosition::new(400, 300));
        let tiny = keep_inside(area(5, 5, 20, 20), PhysicalPosition::new(9, 9), SIZES.whole);
        assert_eq!(tiny, PhysicalPosition::new(5, 5));
    }
}
