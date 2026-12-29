//! Small optional procedural audio output for Linux and Windows.
//!
//! Sound synthesis and platform playback run on a worker so frames never
//! block. Linux uses optional `aplay`; Windows uses its native WinMM WAV player.

#[cfg(target_os = "linux")]
use std::{
    io::Write,
    process::{Command, Stdio},
};
use std::{
    sync::{
        mpsc::{self, SyncSender, TrySendError},
        Arc, Mutex,
    },
    thread,
};

const SAMPLE_RATE: u32 = 22_050;

#[derive(Clone, Copy, Debug)]
pub struct Tone {
    pub frequency: u16,
    pub duration_ms: u16,
    /// 0 sine, 1 square, 2 triangle, 3 sawtooth.
    pub waveform: u8,
    /// Linear output level, 0–100.
    pub volume: u8,
}

pub struct AudioOutput {
    queue: SyncSender<Tone>,
    errors: Arc<Mutex<Vec<String>>>,
}

impl AudioOutput {
    pub fn new() -> Result<Self, String> {
        let (queue, receiver) = mpsc::sync_channel::<Tone>(8);
        let errors = Arc::new(Mutex::new(Vec::new()));
        let worker_errors = Arc::clone(&errors);
        thread::Builder::new()
            .name("numeria-audio".into())
            .spawn(move || {
                let mut reported_failure = false;
                while let Ok(tone) = receiver.recv() {
                    if !reported_failure {
                        if let Err(error) = play(tone) {
                            if let Ok(mut errors) = worker_errors.lock() {
                                errors.push(error);
                            }
                            reported_failure = true;
                        }
                    }
                }
            })
            .map_err(|error| format!("could not start audio worker: {error}"))?;
        Ok(Self { queue, errors })
    }

    /// Queue a sound without waiting for the audio device. The bounded queue
    /// drops excess requests instead of allowing a broken script to build up
    /// unbounded latency.
    pub fn play(&self, tone: Tone) -> Result<(), String> {
        match self.queue.try_send(tone) {
            Ok(()) | Err(TrySendError::Full(_)) => Ok(()),
            Err(TrySendError::Disconnected(_)) => Err("audio worker stopped".into()),
        }
    }

    pub fn drain_errors(&self) -> Vec<String> {
        self.errors
            .lock()
            .map(|mut errors| std::mem::take(&mut *errors))
            .unwrap_or_else(|_| vec!["audio error queue unavailable".into()])
    }
}

fn build_wave(tone: Tone) -> Vec<u8> {
    let sample_count = SAMPLE_RATE * u32::from(tone.duration_ms) / 1000;
    let data_len = sample_count * 2;
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_len).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    wav.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());

    let level = f32::from(tone.volume.min(100)) / 100.0 * 0.36;
    let frequency = f32::from(tone.frequency);
    let duration = sample_count.max(1) as f32;
    for index in 0..sample_count {
        let phase = (index as f32 * frequency / SAMPLE_RATE as f32).fract();
        let raw = match tone.waveform {
            1 => {
                if phase < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            2 => 1.0 - 4.0 * (phase - 0.5).abs(),
            3 => 2.0 * phase - 1.0,
            _ => (phase * std::f32::consts::TAU).sin(),
        };
        let edge = (index as f32 / (SAMPLE_RATE as f32 * 0.008))
            .min((sample_count - index) as f32 / (SAMPLE_RATE as f32 * 0.012))
            .clamp(0.0, 1.0);
        let envelope = edge.min((duration / 2.0).max(1.0));
        let sample = (raw * level * envelope * i16::MAX as f32) as i16;
        wav.extend_from_slice(&sample.to_le_bytes());
    }

    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_wav_has_consistent_pcm_lengths() {
        let wav = build_wave(Tone {
            frequency: 440,
            duration_ms: 100,
            waveform: 0,
            volume: 25,
        });
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(
            u32::from_le_bytes(wav[40..44].try_into().unwrap()),
            2205 * 2
        );
        assert_eq!(wav.len(), 44 + 2205 * 2);
    }
}

#[cfg(target_os = "linux")]
fn play(tone: Tone) -> Result<(), String> {
    let wav = build_wave(tone);
    let mut child = Command::new("aplay")
        .args(["-q", "-t", "wav", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|error| format!("could not start aplay ({error}); install alsa-utils"))?;
    let write_error = match child.stdin.take() {
        Some(mut stdin) => stdin.write_all(&wav).err(),
        None => Some(std::io::Error::new(
            std::io::ErrorKind::BrokenPipe,
            "aplay stdin unavailable",
        )),
    };
    let status = child
        .wait()
        .map_err(|error| format!("could not wait for aplay: {error}"))?;
    if let Some(error) = write_error {
        return Err(format!("could not send sound to aplay: {error}"));
    }
    if status.success() {
        Ok(())
    } else {
        Err(format!("aplay exited with {status}"))
    }
}

#[cfg(target_os = "windows")]
fn play(tone: Tone) -> Result<(), String> {
    use std::{
        os::windows::ffi::OsStrExt,
        sync::atomic::{AtomicU64, Ordering},
    };

    static NEXT_FILE: AtomicU64 = AtomicU64::new(0);
    const SND_FILENAME: u32 = 0x0002_0000;

    #[link(name = "winmm")]
    extern "system" {
        fn PlaySoundW(sound: *const u16, module: *mut std::ffi::c_void, flags: u32) -> i32;
    }

    let path = std::env::temp_dir().join(format!(
        "numeria-{}-{}.wav",
        std::process::id(),
        NEXT_FILE.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&path, build_wave(tone))
        .map_err(|error| format!("could not write temporary sound file: {error}"))?;
    let wide_path: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // PlaySoundW is synchronous here, so the temporary WAV can be removed as soon as it returns.
    let played = unsafe { PlaySoundW(wide_path.as_ptr(), std::ptr::null_mut(), SND_FILENAME) };
    let _ = std::fs::remove_file(&path);
    if played != 0 {
        Ok(())
    } else {
        Err("Windows could not play the generated WAV sound".into())
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn play(_tone: Tone) -> Result<(), String> {
    Err("audio playback is not implemented for this platform".into())
}
