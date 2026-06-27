use anyhow::{anyhow, Context};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;
use tauri::{AppHandle, Manager};

pub struct MicrophoneInfo {
    pub device_name: String,
    pub sample_rate: u32,
}

#[derive(Default)]
pub struct AudioRecorder {
    controller: Option<RecordingController>,
}

struct RecordingController {
    stop_tx: mpsc::Sender<()>,
    done_rx: mpsc::Receiver<Result<PathBuf, String>>,
    join: thread::JoinHandle<()>,
}

impl AudioRecorder {
    pub fn probe_default_input() -> anyhow::Result<MicrophoneInfo> {
        let host = cpal::default_host();
        let device = host
            .default_input_device()
            .ok_or_else(|| anyhow!("No default input device found"))?;
        let config = device.default_input_config()?;
        Ok(MicrophoneInfo {
            device_name: device.name().unwrap_or_else(|_| "Default microphone".to_string()),
            sample_rate: config.sample_rate().0,
        })
    }

    pub fn start(&mut self, target_path: PathBuf) -> anyhow::Result<()> {
        if self.controller.is_some() {
            return Ok(());
        }

        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let (done_tx, done_rx) = mpsc::channel::<Result<PathBuf, String>>();
        let thread_target = target_path.clone();

        let join = thread::spawn(move || {
            let result = record_until_stop(thread_target.clone(), stop_rx)
                .map(|_| thread_target)
                .map_err(|error| error.to_string());
            let _ = done_tx.send(result);
        });

        self.controller = Some(RecordingController {
            stop_tx,
            done_rx,
            join,
        });
        Ok(())
    }

    pub fn stop(&mut self) -> anyhow::Result<PathBuf> {
        let controller = self
            .controller
            .take()
            .ok_or_else(|| anyhow!("Recorder is not running"))?;
        let _ = controller.stop_tx.send(());
        let result = controller
            .done_rx
            .recv()
            .unwrap_or_else(|_| Err("Recording thread stopped unexpectedly".to_string()));
        let _ = controller.join.join();
        result.map_err(anyhow::Error::msg)
    }
}

fn record_until_stop(target_path: PathBuf, stop_rx: mpsc::Receiver<()>) -> anyhow::Result<()> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow!("No default input device found"))?;
    let config = device.default_input_config()?;
    let sample_rate = config.sample_rate().0;
    let channels = config.channels();
    let samples = Arc::new(Mutex::new(Vec::<i16>::new()));
    let sink = samples.clone();
    let err_fn = |err| eprintln!("audio input stream error: {err}");

    let stream = match config.sample_format() {
        cpal::SampleFormat::I16 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[i16], _| push_i16(data, &sink),
            err_fn,
            None,
        )?,
        cpal::SampleFormat::U16 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[u16], _| push_u16(data, &sink),
            err_fn,
            None,
        )?,
        cpal::SampleFormat::F32 => device.build_input_stream(
            &config.clone().into(),
            move |data: &[f32], _| push_f32(data, &sink),
            err_fn,
            None,
        )?,
        _ => return Err(anyhow!("Unsupported microphone sample format")),
    };

    stream.play()?;
    let _ = stop_rx.recv();
    drop(stream);

    if let Some(parent) = target_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let samples = samples.lock().map_err(|e| anyhow!(e.to_string()))?;
    let spec = hound::WavSpec {
        channels,
        sample_rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(&target_path, spec)
        .with_context(|| format!("create {}", target_path.display()))?;
    for sample in samples.iter() {
        writer.write_sample(*sample)?;
    }
    writer.finalize()?;
    Ok(())
}

pub fn sample_path(app: &AppHandle) -> anyhow::Result<PathBuf> {
    Ok(app.path().app_cache_dir()?.join("latest-recording.wav"))
}

fn push_i16(data: &[i16], sink: &Arc<Mutex<Vec<i16>>>) {
    if let Ok(mut samples) = sink.lock() {
        samples.extend_from_slice(data);
    }
}

fn push_u16(data: &[u16], sink: &Arc<Mutex<Vec<i16>>>) {
    if let Ok(mut samples) = sink.lock() {
        samples.extend(data.iter().map(|sample| (*sample as i32 - 32768) as i16));
    }
}

fn push_f32(data: &[f32], sink: &Arc<Mutex<Vec<i16>>>) {
    if let Ok(mut samples) = sink.lock() {
        samples.extend(data.iter().map(|sample| {
            let clamped = sample.clamp(-1.0, 1.0);
            (clamped * i16::MAX as f32) as i16
        }));
    }
}
