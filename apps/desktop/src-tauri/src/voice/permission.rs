//! The permission of macOS to use the microphone.

use std::{sync::mpsc, time::Duration};

use block2::RcBlock;
use objc2::{class, msg_send, runtime::Bool};
use objc2_foundation::NSString;

/// How long the user may think about the question of macOS.
const ANSWER_TIME: Duration = Duration::from_secs(60);
/// `AVAuthorizationStatus`: the user was never asked, or has said yes.
const NOT_ASKED: isize = 0;
const ALLOWED: isize = 3;

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    static AVMediaTypeAudio: &'static NSString;
}

/// Whether Niyeay may use the microphone. The first time, macOS asks the user, and
/// this waits for the answer. So never call it on the main thread.
pub fn ask() -> bool {
    // SAFETY: both functions are documented like this, and may be called on any thread.
    let status: isize = unsafe {
        msg_send![class!(AVCaptureDevice), authorizationStatusForMediaType: AVMediaTypeAudio]
    };
    if status != NOT_ASKED {
        return status == ALLOWED;
    }
    let (sender, answer) = mpsc::channel();
    let on_answer = RcBlock::new(move |is_allowed: Bool| {
        // Nobody listens after a very late answer. The next recording asks again.
        let _ = sender.send(is_allowed.as_bool());
    });
    unsafe {
        let _: () = msg_send![
            class!(AVCaptureDevice),
            requestAccessForMediaType: AVMediaTypeAudio,
            completionHandler: &*on_answer
        ];
    }
    answer.recv_timeout(ANSWER_TIME).unwrap_or(false)
}
