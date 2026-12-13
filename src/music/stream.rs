//! One stereo clock keeps the score in phase even while a stem is silent.
use super::{FILES, Mix};
use bevy::{
    audio::{AddAudioSource, ChannelCount, SampleRate, Source},
    prelude::*,
};
use std::{
    sync::{
        Arc,
        atomic::{AtomicU32, Ordering},
    },
    time::Duration,
};

const RATE: usize = 44_100;
const FRAMES: usize = 64 * RATE;
const RAMP: usize = RATE / 90; // 11 ms, three blocks per capture frame
const N: usize = FILES.len();
type Levels = Arc<[AtomicU32; N]>;

pub(super) fn install(app: &mut App) {
    app.add_audio_source::<Score>().add_systems(Last, sync);
    if std::env::var_os("ICE_MIX_LOG").is_some() {
        app.add_systems(Last, trace);
    }
}

// The capture renderer advances on a fixed clock. Log gains per picture
// and the device position separately so a preview can use the same arrangement.
fn trace(mix: Res<Mix>, sink: Query<&AudioSink, With<AudioPlayer<Score>>>) {
    let ms = sink
        .single()
        .map_or(-1, |s| s.position().as_millis() as i64);
    eprintln!("MIX {ms} {:?}", mix.0);
}

fn publish(levels: &Levels, mix: [f32; N]) {
    for (control, value) in levels.iter().zip(mix) {
        control.store(value.to_bits(), Ordering::Relaxed);
    }
}

// Last reads the targets after the game updates its mix in PostUpdate.
fn sync(
    mut commands: Commands,
    server: Res<AssetServer>,
    clips: Res<Assets<AudioSource>>,
    mut scores: ResMut<Assets<Score>>,
    mix: Res<Mix>,
    mut loading: Local<Option<[Handle<AudioSource>; N]>>,
    mut playing: Local<Option<Levels>>,
) {
    if let Some(levels) = playing.as_ref() {
        publish(levels, mix.0);
        return;
    }
    let handles = loading.get_or_insert_with(|| FILES.map(|file| server.load(file)));
    if !handles.iter().all(|h| clips.contains(h)) {
        return;
    }
    let score = Score {
        clips: handles.each_ref().map(|h| clips.get(h).unwrap().clone()),
        levels: default(),
    };
    publish(&score.levels, mix.0);
    *playing = Some(score.levels.clone());
    *loading = None;
    commands.spawn(AudioPlayer(scores.add(score)));
}

#[derive(Asset, TypePath, Clone)]
struct Score {
    clips: [AudioSource; N],
    levels: Levels,
}

type Reader = <AudioSource as Decodable>::Decoder;

struct Transport {
    score: Score,
    readers: [Reader; N],
    next_loop: [Option<Reader>; N],
    from: [f32; N],
    to: [f32; N],
    sample: usize,
}

impl Decodable for Score {
    type Decoder = Transport;
    fn decoder(&self) -> Transport {
        Transport {
            score: self.clone(),
            readers: self.clips.each_ref().map(Decodable::decoder),
            next_loop: default(),
            from: [0.; N],
            to: [0.; N],
            sample: 0,
        }
    }
}

impl Iterator for Transport {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let frame = self.sample / 2;
        if self.sample.is_multiple_of(2 * RAMP) {
            self.from = self.to;
            self.to = self
                .score
                .levels
                .each_ref()
                .map(|v| f32::from_bits(v.load(Ordering::Relaxed)));
            // Open one Vorbis header at a time during the last six blocks.
            let remaining = (FRAMES - frame) / RAMP;
            if remaining <= N {
                let i = N - remaining;
                self.next_loop[i] = Some(self.score.clips[i].decoder());
            }
        }
        let t = (frame % RAMP + 1) as f32 / RAMP as f32;
        let mut out = 0.;
        for (i, reader) in self.readers.iter_mut().enumerate() {
            let gain = self.from[i] + t * (self.to[i] - self.from[i]);
            out += reader.next().unwrap_or(0.) * gain;
        }
        self.sample += 1;
        // Drop codec padding at the same stereo frame on every stem.
        if self.sample == FRAMES * 2 {
            for (reader, next) in self.readers.iter_mut().zip(&mut self.next_loop) {
                *reader = next.take().unwrap();
            }
            self.sample = 0;
        }
        Some(out)
    }
}

impl Source for Transport {
    fn current_span_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }
    fn sample_rate(&self) -> SampleRate {
        SampleRate::new(RATE as u32).unwrap()
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Render stereo frames through the live transport, changing gains every 490 frames.
#[cfg(test)]
pub(super) fn offline(
    sources: [AudioSource; N],
    mut changes: impl FnMut(usize) -> [f32; N],
    frames: usize,
) -> Vec<f32> {
    let score = Score {
        clips: sources,
        levels: default(),
    };
    let mut player = score.decoder();
    let mut out = Vec::with_capacity(frames * 2);
    for start in (0..frames).step_by(RAMP) {
        publish(&score.levels, changes(start));
        out.extend(player.by_ref().take(2 * RAMP.min(frames - start)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_stems_share_the_same_stereo_loop() {
        let clips = FILES.map(|name| {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("assets")
                .join(name);
            let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            let page = bytes.windows(4).rposition(|b| b == b"OggS").unwrap();
            let frames = u64::from_le_bytes(bytes[page + 6..page + 14].try_into().unwrap());
            assert_eq!(frames, FRAMES as u64, "{name}");
            let clip = AudioSource {
                bytes: bytes.into(),
            };
            let stream = clip.decoder();
            assert_eq!(stream.channels().get(), 2, "{name}");
            assert_eq!(stream.sample_rate().get(), RATE as u32, "{name}");
            let samples = stream.count();
            eprintln!("{name}: {frames} stereo frames, {} decoded", samples / 2);
            assert!(
                (2 * FRAMES..=2 * (FRAMES + 2048)).contains(&samples),
                "{name}"
            );
            clip
        });
        let mix = offline(clips, |_| [0.15; N], FRAMES + 2 * RAMP);
        let (first, repeat) = mix.split_at(2 * FRAMES);
        assert_eq!(&first[2 * RAMP..4 * RAMP], &repeat[2 * RAMP..]);
        assert!(
            first
                .as_chunks::<2>()
                .0
                .iter()
                .any(|[l, r]| (l - r).abs() > 0.001)
        );
        assert!(first.iter().all(|v| v.is_finite() && v.abs() < 1.));
        for ch in 0..2 {
            assert!((first[first.len() - 2 + ch] - repeat[ch]).abs() < 0.06);
        }
    }
}
