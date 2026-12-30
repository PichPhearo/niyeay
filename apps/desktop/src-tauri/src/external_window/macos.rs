//! The macOS version. A program counts as one window here, because macOS brings
//! whole programs to the front.
//!
//! Converting selected text does not work yet, so nothing reads from other programs.

use std::{
    ptr::NonNull,
    sync::{
        OnceLock,
        atomic::{AtomicBool, Ordering},
    },
};

use block2::RcBlock;
use objc2::{
    ClassType, MainThreadMarker, define_class, ffi::object_setClass, runtime::NSObjectProtocol, sel,
};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationOptions, NSPanel, NSRunningApplication, NSWindow,
    NSWindowCollectionBehavior, NSWindowStyleMask, NSWorkspace,
    NSWorkspaceDidActivateApplicationNotification,
};
use objc2_core_graphics::{
    CGEvent, CGEventFlags, CGEventSource, CGEventSourceStateID, CGEventTapLocation,
    CGPreflightPostEventAccess, CGRequestPostEventAccess,
};
use objc2_foundation::NSNotification;
use tauri::{AppHandle, Manager, WebviewWindow};

use super::InFront;
use crate::home_window;

/// The places of the keys on the keyboard.
const KEY_V: u16 = 9;
const KEY_RETURN: u16 = 36;

/// The page of the system settings where the user allows Niyeay to press keys.
const SETTINGS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";

static APP: OnceLock<AppHandle> = OnceLock::new();
/// Whether the user is in the main window. macOS only knows which program is in
/// front, and the floating window belongs to the same one.
static IS_IN_HOME: AtomicBool = AtomicBool::new(false);

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    safe fn AXIsProcessTrusted() -> u8;
}

define_class!(
    // SAFETY: a panel has no rules for its subclasses, and this one has no `Drop`.
    #[unsafe(super(NSPanel))]
    #[name = "NiyeayFloatingPanel"]
    struct FloatingPanel;

    impl FloatingPanel {
        /// A window without a frame could not be typed into otherwise.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }
    }
);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExternalWindow {
    process: i32,
    /// The main window of Niyeay.
    is_home: bool,
}

impl ExternalWindow {
    /// A window of Niyeay itself. Only the main window can take text like another
    /// program.
    #[expect(clippy::unnecessary_wraps, reason = "same as on Windows")]
    pub fn of(window: &WebviewWindow) -> tauri::Result<Self> {
        Ok(Self {
            process: own_process(),
            is_home: window.label() == home_window::LABEL,
        })
    }

    pub fn title(self) -> String {
        if self.is_home {
            return "Niyeay".to_owned();
        }
        let name = self.program().and_then(|program| program.localizedName());
        name.map(|name| name.to_string()).unwrap_or_default()
    }

    pub fn exists(self) -> bool {
        if self.is_home {
            return home().is_some_and(|home| home.is_visible().unwrap_or(false));
        }
        self.program()
            .is_some_and(|program| !program.isTerminated())
    }

    /// Asks macOS to bring the program to the front. Check with [`in_front`].
    pub fn activate(self) {
        if self.is_home {
            // A refusal is found by the check.
            let _ = home().map(|home| home.set_focus());
            return;
        }
        let Some(app) = APP.get() else { return };
        let _ = app.run_on_main_thread(move || {
            if let Some(program) = self.program() {
                let_go_to(&program);
                program.activateWithOptions(NSApplicationActivationOptions::empty());
            }
        });
    }

    /// Presses Command+V, but only if this program is in front.
    pub fn paste(self) -> bool {
        let home = self.is_home.then_some(self);
        if in_front(home) != InFront::Other(self) || !can_insert() {
            return false;
        }
        let press = |is_down| {
            let event = CGEvent::new_keyboard_event(None, KEY_V, is_down);
            CGEvent::set_flags(event.as_deref(), CGEventFlags::MaskCommand);
            event
        };
        let (Some(down), Some(up)) = (press(true), press(false)) else {
            return false;
        };
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&down));
        CGEvent::post(CGEventTapLocation::HIDEventTap, Some(&up));
        true
    }

    /// Selected text cannot be converted yet.
    pub fn copy(self) -> bool {
        false
    }

    pub fn is_terminal(self) -> bool {
        false
    }

    fn program(self) -> Option<objc2::rc::Retained<NSRunningApplication>> {
        NSRunningApplication::runningApplicationWithProcessIdentifier(self.process)
    }
}

/// Since macOS 14, the program in front has to agree that another one comes there.
fn let_go_to(program: &NSRunningApplication) {
    let Some(main_thread) = MainThreadMarker::new() else {
        return;
    };
    let niyeay = NSApplication::sharedApplication(main_thread);
    if niyeay.respondsToSelector(sel!(yieldActivationToApplication:)) {
        niyeay.yieldActivationToApplication(program);
    }
}

fn own_process() -> i32 {
    std::process::id().cast_signed()
}

fn home() -> Option<WebviewWindow> {
    APP.get()?.get_webview_window(home_window::LABEL)
}

/// `home` is the main window of Niyeay, if it is there. It counts as another
/// program, so that the user can type into it with the typing box.
pub fn in_front(home: Option<ExternalWindow>) -> InFront {
    let Some(program) = NSWorkspace::sharedWorkspace().frontmostApplication() else {
        return InFront::Nothing;
    };
    let process = program.processIdentifier();
    if process != own_process() {
        let is_home = false;
        return InFront::Other(ExternalWindow { process, is_home });
    }
    match home {
        Some(home) if IS_IN_HOME.load(Ordering::Acquire) => InFront::Other(home),
        _ => InFront::Niyeay,
    }
}

/// The main window got or lost the focus.
pub fn set_in_home(is_in_home: bool) {
    IS_IN_HOME.store(is_in_home, Ordering::Release);
}

/// Shows the window on every desktop, and over programs in full screen. macOS only
/// allows the second for a panel, and Tauri cannot make one. So its window becomes
/// one. Call this on the main thread, before the window is shown.
pub fn float_everywhere(window: &WebviewWindow) -> tauri::Result<()> {
    let window = window.ns_window()?.cast::<NSWindow>();
    // SAFETY: this is the window of Tauri, which exists until Niyeay ends. A panel is
    // a window without further data, so everything that Tauri does with it still works.
    let window = unsafe {
        object_setClass(window.cast(), FloatingPanel::class());
        &*window
    };
    window.setStyleMask(window.styleMask() | NSWindowStyleMask::NonactivatingPanel);
    window.setHidesOnDeactivate(false);
    window.setCollectionBehavior(
        NSWindowCollectionBehavior::CanJoinAllSpaces
            | NSWindowCollectionBehavior::FullScreenAuxiliary,
    );
    Ok(())
}

/// Whether Niyeay is the program that the user works with.
pub fn is_niyeay_active() -> bool {
    MainThreadMarker::new()
        .is_some_and(|main_thread| NSApplication::sharedApplication(main_thread).isActive())
}

/// Calls `on_change` each time the user goes to another program. A click on the
/// icon brings Niyeay to the front, and then it is too late to ask. Call this once,
/// on the main thread.
pub fn watch(app: &AppHandle, on_change: impl Fn(&AppHandle, ExternalWindow) + 'static) {
    if APP.set(app.clone()).is_err() {
        return;
    }
    let app = app.clone();
    let on_activation = RcBlock::new(move |_: NonNull<NSNotification>| {
        if let InFront::Other(window) = in_front(None) {
            on_change(&app, window);
        }
    });
    let center = NSWorkspace::sharedWorkspace().notificationCenter();
    // SAFETY: macOS sends this notification on the main thread, where the block was
    // made. The center keeps the block, and the watching never ends.
    unsafe {
        center.addObserverForName_object_queue_usingBlock(
            Some(NSWorkspaceDidActivateApplicationNotification),
            None,
            None,
            &on_activation,
        );
    }
}

/// Whether the user has allowed Niyeay to press keys in other programs.
pub fn can_insert() -> bool {
    AXIsProcessTrusted() != 0 || CGPreflightPostEventAccess()
}

/// Puts Niyeay on the list of the system settings and shows it to the user.
pub fn ask_to_insert() -> Result<(), String> {
    CGRequestPostEventAccess();
    tauri_plugin_opener::open_url(SETTINGS, None::<&str>)
        .map_err(|error| format!("The system settings could not be opened: {error}"))
}

/// Menus do not open from a single key on a Mac.
pub fn keep_menus_closed() {}

/// Whether the user has let go of Enter and the keys used in shortcuts. No
/// other key is looked at.
pub fn shortcut_keys_are_up() -> bool {
    let state = CGEventSourceStateID::HIDSystemState;
    let held = CGEventFlags::MaskControl
        | CGEventFlags::MaskShift
        | CGEventFlags::MaskAlternate
        | CGEventFlags::MaskCommand;
    !CGEventSource::flags_state(state).intersects(held)
        && !CGEventSource::key_state(state, KEY_RETURN)
}

/// The clipboard of macOS. Only text can be put there so far.
pub mod clipboard {
    use objc2_app_kit::{NSPasteboard, NSPasteboardTypeString};
    use objc2_foundation::NSString;

    use super::ExternalWindow;

    pub struct Saved;

    pub fn version() -> u32 {
        0
    }

    pub fn belongs_to(_owner: ExternalWindow) -> bool {
        false
    }

    pub fn text() -> Option<String> {
        None
    }

    pub fn save() -> Option<Saved> {
        None
    }

    pub fn put_text(_owner: ExternalWindow, text: &str) -> bool {
        let clipboard = NSPasteboard::generalPasteboard();
        clipboard.clearContents();
        // SAFETY: a constant of macOS.
        let kind = unsafe { NSPasteboardTypeString };
        clipboard.setString_forType(&NSString::from_str(text), kind)
    }

    pub fn restore(_owner: ExternalWindow, _saved: &Saved) -> bool {
        false
    }
}
