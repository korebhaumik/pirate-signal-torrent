//! Sound output through WASAPI in shared mode. One thread owns every COM object
//! and moves to the new default device when it changes.
use super::{super::media::RATE, Device, Fill};
use anyhow::{Context, Result};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::SeqCst},
        mpsc::{SyncSender, sync_channel},
    },
    thread::{self, Thread},
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::HANDLE,
        Media::{Audio::*, Multimedia::WAVE_FORMAT_IEEE_FLOAT},
        System::{Com::*, Threading::*},
    },
    core::{Owned, w},
};

/// Queued sound in units of 100 ns. It covers late wakeups of a busy system.
const BUFFER: i64 = 50 * 10_000;
/// How often to look for a new default device.
const CHECK: Duration = Duration::from_secs(1);

struct Apartment;
impl Apartment {
    fn enter() -> Result<Self> {
        // SAFETY: balanced by the drop, on the same thread.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Self)
    }
}
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

struct Stream {
    client: IAudioClient,
    render: IAudioRenderClient,
    event: Owned<HANDLE>,
    frames: u32,
    /// Seconds between leaving our buffer and being audible.
    latency: f64,
    device: String,
    started: bool,
}

fn default_device(devices: &IMMDeviceEnumerator) -> Result<(IMMDevice, String)> {
    // SAFETY: the returned ID is a string that this function must free.
    unsafe {
        let device = devices.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        let id = device.GetId()?;
        let name = String::from_utf16_lossy(id.as_wide());
        CoTaskMemFree(Some(id.0.cast()));
        Ok((device, name))
    }
}

impl Stream {
    fn open(devices: &IMMDeviceEnumerator) -> Result<Self> {
        let (endpoint, device) = default_device(devices)?;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
            nChannels: 2,
            nSamplesPerSec: RATE as u32,
            nAvgBytesPerSec: RATE as u32 * 8,
            nBlockAlign: 8,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        // SAFETY: the format outlives the call that reads it, and the event
        // lives in the same struct as the client that signals it.
        unsafe {
            let client: IAudioClient = endpoint.Activate(CLSCTX_ALL, None)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                // Windows converts to the rate and speakers of the device.
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                BUFFER,
                0,
                &format,
                None,
            )?;
            let event = Owned::new(CreateEventW(None, false, false, None)?);
            client.SetEventHandle(*event)?;
            Ok(Self {
                render: client.GetService()?,
                frames: client.GetBufferSize()?,
                latency: client.GetStreamLatency()? as f64 / 1e7,
                client,
                event,
                device,
                started: false,
            })
        }
    }

    /// Top up the device's buffer, then wait until it wants more.
    fn play(&mut self, fill: &Fill) -> Result<()> {
        // SAFETY: GetBuffer returns room for `free` stereo float frames, which
        // stays ours until ReleaseBuffer.
        unsafe {
            let queued = self.client.GetCurrentPadding()?;
            let free = self.frames.saturating_sub(queued);
            if free > 0 {
                let data = self.render.GetBuffer(free)?.cast::<f32>();
                let samples = std::slice::from_raw_parts_mut(data, free as usize * 2);
                fill(samples, f64::from(queued) / RATE + self.latency);
                self.render.ReleaseBuffer(free, 0)?;
            }
            if !self.started {
                self.client.Start()?;
                self.started = true;
            }
            WaitForSingleObject(*self.event, 100);
        }
        Ok(())
    }

    fn pause(&mut self) -> Result<()> {
        if self.started {
            unsafe { self.client.Stop() }?;
            self.started = false;
        }
        Ok(())
    }
}

/// Plays until the output closes. Only a failure to open the first device is
/// reported; later ones are retried while the video continues without sound.
fn run(fill: &Fill, control: &Control, opened: &SyncSender<Result<()>>) -> Result<()> {
    let _apartment = Apartment::enter()?;
    let devices: IMMDeviceEnumerator =
        unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
    let mut stream = Some(Stream::open(&devices)?);
    // Ask not to be held up by the decoders. Sound also plays without this.
    let _ = unsafe { AvSetMmThreadCharacteristicsW(w!("Playback"), &mut 0) };
    let _ = opened.send(Ok(()));
    let mut checked = Instant::now();
    while !control.closed.load(SeqCst) {
        if !control.running.load(SeqCst) {
            if stream.as_mut().is_some_and(|s| s.pause().is_err()) {
                stream = None;
            }
            thread::park_timeout(CHECK);
            continue;
        }
        if checked.elapsed() >= CHECK {
            checked = Instant::now();
            let current = default_device(&devices).ok().map(|(_, name)| name);
            if current.is_none() || current.as_ref() != stream.as_ref().map(|s| &s.device) {
                stream = Stream::open(&devices).ok();
            }
        }
        match &mut stream {
            // An unplugged device fails here until the next check replaces it.
            Some(playing) => {
                if playing.play(fill).is_err() {
                    stream = None;
                }
            }
            // This callback is also the playback clock, so keep calling it.
            None => {
                let start = Instant::now();
                fill(&mut [0.0; (RATE / 100.0) as usize * 2], 0.0);
                thread::sleep(Duration::from_millis(10).saturating_sub(start.elapsed()));
            }
        }
    }
    Ok(())
}

#[derive(Default)]
struct Control {
    running: AtomicBool,
    closed: AtomicBool,
}

pub(in crate::player) struct Output {
    control: Arc<Control>,
    thread: Thread,
}

impl Output {
    pub fn open(fill: Fill) -> Result<Self> {
        let control = Arc::new(Control::default());
        let (opened, result) = sync_channel(1);
        let shared = control.clone();
        let thread = thread::Builder::new()
            .name("audio-output".into())
            .spawn(move || {
                if let Err(error) = run(&fill, &shared, &opened) {
                    let _ = opened.send(Err(error));
                }
            })?
            .thread()
            .clone();
        let output = Self { control, thread };
        result.recv()?.context("Cannot open the audio output")?;
        Ok(output)
    }
}

impl Device for Output {
    fn run(&mut self, run: bool) {
        if self.control.running.swap(run, SeqCst) != run {
            self.thread.unpark();
        }
    }
}

impl Drop for Output {
    // The thread owns the callback and releases it when it notices this. Not
    // waiting for it keeps a slow audio driver from freezing the window.
    fn drop(&mut self) {
        self.control.closed.store(true, SeqCst);
        self.thread.unpark();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    /// Machines without a sound device, like build servers, must report that
    /// instead of hanging. The others must ask for sound at the real rate.
    #[test]
    fn the_output_keeps_time_or_explains_that_there_is_no_device() {
        let count = Arc::new(AtomicUsize::new(0));
        let filled = count.clone();
        let fill: Fill = Box::new(move |out, latency| {
            assert!((0.0..1.0).contains(&latency));
            out.fill(0.0);
            filled.fetch_add(out.len() / 2, SeqCst);
        });
        let mut output = match Output::open(fill) {
            Ok(output) => output,
            Err(error) => {
                eprintln!("No sound device to test: {error:#}");
                assert_eq!(error.to_string(), "Cannot open the audio output");
                return;
            }
        };
        assert_eq!(count.load(SeqCst), 0);
        output.run(true);
        thread::sleep(Duration::from_secs(1));
        output.run(false);
        thread::sleep(Duration::from_millis(200));
        let played = count.load(SeqCst);
        let seconds = played as f64 / RATE;
        assert!((0.8..1.4).contains(&seconds), "{seconds} s");
        thread::sleep(Duration::from_millis(200));
        assert_eq!(count.load(SeqCst), played);
        drop(output);
        let start = Instant::now();
        while Arc::strong_count(&count) > 1 {
            assert!(start.elapsed() < Duration::from_secs(3), "Still running");
            thread::sleep(Duration::from_millis(10));
        }
    }
}
