//! The three forms of the window: full, a floating icon, and the small typing
//! box that opens from the icon.
//!
//! It is one window in three forms, so the text stays and no second web page
//! uses memory. The icon stays visible beside the open box. Both forms have the
//! same window size: the page can then animate between them, and `click_area`
//! lets clicks beside them through.

use std::sync::{Mutex, MutexGuard, PoisonError};

use serde::Serialize;
use tauri::{
    Emitter, LogicalPosition, LogicalSize, LogicalUnit, Manager, PhysicalPosition, PhysicalRect,
    PhysicalSize, State, WebviewWindow,
};

use crate::{click_area, saved_place, voice::Voice};

// Both have a see-through edge of 10 pixels for the shadow, which the page draws.
const ICON_SIZE: LogicalSize<f64> = LogicalSize::new(68.0, 68.0);
const BOX_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 240.0);
/// The box above or below the icon. Their see-through edges overlap.
const WINDOW_SIZE: LogicalSize<f64> = LogicalSize::new(360.0, 298.0);
/// Space between the icon and the edges of the screen at first.
const MARGIN: f64 = 8.0;
/// Sent to the page with a `WindowState`.
const CHANGED: &str = "window-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Form {
    #[default]
    Full,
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

#[derive(Default)]
struct Mode {
    form: Form,
    /// Where the full window was.
    full: Option<Placement>,
    /// Where the icon is, or will be when the box closes.
    icon: Option<PhysicalPosition<i32>>,
    corner: Corner,
}

#[derive(Debug, Clone, Copy)]
struct Placement {
    /// Of the whole window, with its frame.
    position: PhysicalPosition<i32>,
    /// Without the frame.
    size: PhysicalSize<u32>,
    maximized: bool,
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

// Not async, so that it runs on the thread that owns the window.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "commands own their arguments"
)]
pub fn show_full_window(window: WebviewWindow) -> Result<(), String> {
    change(&window, Form::Full)?;
    window.show().map_err(|error| error.to_string())?;
    window.unminimize().map_err(|error| error.to_string())?;
    window.set_focus().map_err(|error| error.to_string())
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
    if window.state::<WindowMode>().lock().form == Form::Full {
        return Ok(());
    }
    let move_to_mouse = || {
        let mouse = window.cursor_position()?;
        let grab: PhysicalPosition<f64> = grab.to_physical(window.scale_factor()?);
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
    if mode.form == Form::Full {
        return Ok(());
    }
    let settle = |mode: &mut Mode| {
        leave(&window, mode)?;
        show_floating(&window, mode, mode.form)?;
        window.emit(CHANGED, mode.state())
    };
    settle(&mut mode).map_err(|error| error.to_string())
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
    let place = saved_place::load(window.app_handle());
    window.state::<WindowMode>().lock().icon = place;
    click_area::prepare(window).map_err(|error| error.to_string())?;
    let changed = change(window, Form::Icon);
    // Without this, a failure would leave Niyeay running but invisible.
    window.show().map_err(|error| error.to_string())?;
    changed
}

/// Hides the window. Its text stays.
pub fn hide(window: &WebviewWindow) -> Result<(), String> {
    window.state::<Voice>().cancel(window.label());
    window.hide().map_err(|error| error.to_string())?;
    let form = window.state::<WindowMode>().lock().form;
    // The full window stays as it is: leaving the maximized state would show it.
    if form == Form::Box {
        change(window, Form::Icon)?;
    }
    Ok(())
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
        leave(window, &mut mode).map_err(describe)?;
        match form {
            Form::Full => show_full(window, &mode),
            Form::Icon | Form::Box => show_floating(window, &mut mode, form),
        }
        .map_err(describe)?;
        mode.form = form;
        // The microphone must never stay on without its stop button.
        if form == Form::Icon {
            window.state::<Voice>().cancel(window.label());
        }
    }
    // Also without a change: the page may be in the middle of an animation.
    window.emit(CHANGED, mode.state()).map_err(describe)
}

/// Remembers where the current form is.
fn leave(window: &WebviewWindow, mode: &mut Mode) -> tauri::Result<()> {
    match mode.form {
        Form::Full => {
            // A minimized window has no useful size, and cannot get a new one.
            if window.is_minimized()? {
                window.unminimize()?;
            }
            let frame = frame_size(window)?;
            let maximized = window.is_maximized()?;
            if maximized {
                window.unmaximize()?;
            }
            mode.full = Some(placement(window, frame, maximized)?);
        }
        Form::Icon | Form::Box => {
            // The user may have moved it.
            let window_position = window.outer_position()?;
            let offset = icon_offset(mode.corner, sizes(window.scale_factor()?));
            mode.icon = Some(PhysicalPosition::new(
                window_position.x + offset.x,
                window_position.y + offset.y,
            ));
        }
    }
    Ok(())
}

fn show_full(window: &WebviewWindow, mode: &Mode) -> tauri::Result<()> {
    click_area::limit(window, &[])?;
    window.set_always_on_top(false)?;
    window.set_focusable(true)?;
    window.set_shadow(true)?;
    window.set_decorations(true)?;
    window.set_resizable(true)?;
    window.set_maximizable(true)?;
    // Before the size, because changing the limits ends the maximized state.
    let windows = &window.config().app.windows;
    let config = windows.iter().find(|config| config.label == window.label());
    let min_size = config.and_then(|c| Some(LogicalSize::new(c.min_width?, c.min_height?)));
    window.set_min_size(min_size)?;
    if let Some(full) = mode.full {
        place(window, full)?;
    }
    Ok(())
}

/// Shows the icon or the box.
fn show_floating(window: &WebviewWindow, mode: &mut Mode, form: Form) -> tauri::Result<()> {
    let (area, scale) = screen_of(window, mode.icon)?;
    let sizes = sizes(scale);
    let icon = match mode.icon {
        Some(icon) => keep_inside(area, icon, sizes.icon),
        None => {
            let margin = LogicalUnit::new(MARGIN).to_physical::<i32>(scale).0;
            bottom_right(area, sizes.icon, margin)
        }
    };
    let corner = choose_corner(area, icon, sizes, mode.corner);
    let offset = icon_offset(corner, sizes);
    let position = PhysicalPosition::new(icon.x - offset.x, icon.y - offset.y);

    // First, so that the icon is not seen in its old corner.
    let icon_area = (offset, sizes.icon.cast());
    let box_area = (box_offset(corner, sizes), sizes.typing_box.cast());
    if form == Form::Icon {
        click_area::limit(window, &[icon_area])?;
    } else {
        click_area::limit(window, &[icon_area, box_area])?;
    }
    let is_floating = mode.form != Form::Full;
    if !is_floating || window.outer_position()? != position {
        float(window, position)?;
    }
    // Clicking the icon must not take the focus from the other program.
    window.set_focusable(form == Form::Box)?;

    if form == Form::Icon {
        saved_place::save(window.app_handle(), icon);
    }
    mode.icon = Some(icon);
    mode.corner = corner;
    Ok(())
}

/// Shows the window without a frame, above other programs.
fn float(window: &WebviewWindow, position: PhysicalPosition<i32>) -> tauri::Result<()> {
    window.set_maximizable(false)?;
    window.set_resizable(false)?;
    window.set_decorations(false)?;
    window.set_shadow(false)?;
    window.set_min_size(Some(WINDOW_SIZE))?;
    // The position first and last: another screen can have another scale.
    window.set_position(position)?;
    window.set_size(WINDOW_SIZE)?;
    window.set_position(position)?;
    window.set_always_on_top(true)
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

/// How much the frame adds to the size of the page.
fn frame_size(window: &WebviewWindow) -> tauri::Result<PhysicalSize<u32>> {
    let (outer, inner) = (window.outer_size()?, window.inner_size()?);
    Ok(PhysicalSize::new(
        outer.width.saturating_sub(inner.width),
        outer.height.saturating_sub(inner.height),
    ))
}

fn placement(
    window: &WebviewWindow,
    frame: PhysicalSize<u32>,
    maximized: bool,
) -> tauri::Result<Placement> {
    // `inner_size` is out of date right after `unmaximize`. This is not.
    let outer = window.outer_size()?;
    Ok(Placement {
        position: window.outer_position()?,
        size: PhysicalSize::new(
            outer.width.saturating_sub(frame.width),
            outer.height.saturating_sub(frame.height),
        ),
        maximized,
    })
}

fn place(window: &WebviewWindow, placement: Placement) -> tauri::Result<()> {
    // The position first: another screen can have another scale.
    window.set_position(placement.position)?;
    window.set_size(placement.size)?;
    if placement.maximized {
        window.maximize()?;
    }
    Ok(())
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
