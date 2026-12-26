#[cfg(target_os = "macos")]
use objc2::{rc::Retained, runtime::ProtocolObject};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSActivityOptions, NSObjectProtocol, NSProcessInfo, ns_string};
#[cfg(windows)]
use windows::Win32::System::Power::*;

/// Keeps the display awake while a video plays. Windows ties the request to the
/// thread that made it, so create and drop this on the UI thread.
pub(super) struct Awake {
    #[cfg(target_os = "macos")]
    token: Retained<ProtocolObject<dyn NSObjectProtocol>>,
}

impl Awake {
    #[cfg(target_os = "macos")]
    pub fn new() -> Self {
        let options =
            NSActivityOptions::UserInitiated | NSActivityOptions::IdleDisplaySleepDisabled;
        Self {
            token: NSProcessInfo::processInfo()
                .beginActivityWithOptions_reason(options, ns_string!("Playing video")),
        }
    }

    #[cfg(windows)]
    pub fn new() -> Self {
        // SAFETY: this only sets flags of the calling thread.
        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED);
        }
        Self {}
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY: the token came from beginActivityWithOptions and ends once.
        #[cfg(target_os = "macos")]
        unsafe {
            NSProcessInfo::processInfo().endActivity(&self.token);
        }
        // SAFETY: as in `new`. This clears the flags set there.
        #[cfg(windows)]
        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS);
        }
    }
}
