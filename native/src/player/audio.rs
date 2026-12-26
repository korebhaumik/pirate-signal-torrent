//! The sound output of each platform. Both follow changes of the system's
//! default device by themselves.
use anyhow::Result;

#[cfg(target_os = "macos")]
#[path = "audio/macos.rs"]
mod system;
#[cfg(windows)]
#[path = "audio/windows.rs"]
mod system;
pub(super) use system::Output;

/// Fills interleaved stereo samples that will be heard after `latency` seconds.
pub(super) type Fill = Box<dyn Fn(&mut [f32], f64) + Send + Sync>;

/// An open audio device that calls its `Fill` while running.
pub(super) trait Device: Send {
    /// Must not be called while holding a lock that the fill callback takes.
    fn run(&mut self, run: bool);
}

pub(super) fn open(fill: Fill) -> Result<Box<dyn Device>> {
    Ok(Box::new(Output::open(fill)?))
}
