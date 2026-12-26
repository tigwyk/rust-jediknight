//! A channel the mixer pans.
//!
//! `bevy_audio`'s sink has no pan, so the pan is applied where the samples are read: the asset
//! carries the mixer's last dot for the channel, and its decoder scales each ear's sample by it.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bevy::audio::{AudioSource, ChannelCount, Decodable, Sample, SampleRate, Source};
use bevy::prelude::*;

/// The mixer's pan on one channel, as the bits of a dot of the listener's right with the direction
/// to the sound.
pub type Pan = Arc<AtomicU32>;

/// The two gains a pan gives, the left ear's first. `stdSound_BufferSetPan` scales the dot by 2000
/// into DirectSound's hundredths of a decibel (`0x437360`), and `SetPan` attenuates the far channel
/// by that many: it keeps `10^-dot` of its amplitude, and the near ear all of it.
pub fn gains(pan: f32) -> (f32, f32) {
    if pan >= 0.0 {
        (10f32.powf(-pan), 1.0)
    } else {
        (1.0, 10f32.powf(pan))
    }
}

/// A wav on a channel the mixer pans.
#[derive(Asset, Debug, Clone, TypePath)]
pub struct PannedWav {
    pub bytes: AudioSource,
    pub pan: Pan,
}

impl Decodable for PannedWav {
    type Decoder = Panned<<AudioSource as Decodable>::Decoder>;

    fn decoder(&self) -> Self::Decoder {
        Panned {
            inner: self.bytes.decoder(),
            pan: self.pan.clone(),
            pending: None,
            right: false,
        }
    }
}

/// The wav's samples, stereo out: a mono sample goes to both ears, each scaled by its gain, and a
/// stereo frame's channels are scaled in place. The pan is read on every sample.
pub struct Panned<S> {
    inner: S,
    pan: Pan,
    /// A mono sample whose right-ear copy is still owed.
    pending: Option<Sample>,
    right: bool,
}

impl<S: Source> Iterator for Panned<S> {
    type Item = Sample;

    fn next(&mut self) -> Option<Sample> {
        let (left, right) = gains(f32::from_bits(self.pan.load(Ordering::Relaxed)));
        if let Some(sample) = self.pending.take() {
            return Some(sample * right);
        }
        let sample = self.inner.next()?;
        if self.inner.channels().get() == 1 {
            self.pending = Some(sample);
            return Some(sample * left);
        }
        // The first channel of a frame is the left ear.
        let flipped = !self.right;
        let is_right = std::mem::replace(&mut self.right, flipped);
        Some(sample * if is_right { right } else { left })
    }
}

impl<S: Source> Source for Panned<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner
            .current_span_len()
            .map(|n| if self.inner.channels().get() == 1 { n * 2 } else { n })
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::new(2).unwrap()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct VecSource {
        samples: std::vec::IntoIter<Sample>,
        channels: u16,
    }

    impl Iterator for VecSource {
        type Item = Sample;

        fn next(&mut self) -> Option<Sample> {
            self.samples.next()
        }
    }

    impl Source for VecSource {
        fn current_span_len(&self) -> Option<usize> {
            Some(self.samples.len())
        }

        fn channels(&self) -> ChannelCount {
            ChannelCount::new(self.channels).unwrap()
        }

        fn sample_rate(&self) -> SampleRate {
            SampleRate::new(22050).unwrap()
        }

        fn total_duration(&self) -> Option<Duration> {
            None
        }
    }

    fn panned(pan: Pan, samples: &[Sample], channels: u16) -> Panned<VecSource> {
        Panned {
            inner: VecSource {
                samples: samples.to_vec().into_iter(),
                channels,
            },
            pan,
            pending: None,
            right: false,
        }
    }

    /// DirectSound's law: the far ear keeps `10^-dot` of the amplitude, the near one all of it.
    #[test]
    fn the_far_ear_loses_ten_decibels_per_unit() {
        assert_eq!(gains(0.0), (1.0, 1.0));
        let (left, right) = gains(0.5);
        assert!((left - 0.3162).abs() < 1e-4 && right == 1.0, "{left}");
        let (left, right) = gains(-1.0);
        assert_eq!(left, 1.0);
        assert!((right - 0.1).abs() < 1e-6, "{right}");
    }

    #[test]
    fn a_mono_sample_reaches_both_ears_and_a_frame_keeps_its_channels() {
        let pan: Pan = Arc::new(AtomicU32::new(0.0f32.to_bits()));
        let all: Vec<Sample> = panned(pan.clone(), &[0.5, -0.25], 1).collect();
        assert_eq!(all, [0.5, 0.5, -0.25, -0.25]);
        // Full right: the left ear keeps a tenth. The new pan is read on the very next sample.
        let mut mono = panned(pan.clone(), &[1.0, 1.0], 1);
        assert_eq!(mono.next(), Some(1.0));
        pan.store(1.0f32.to_bits(), Ordering::Relaxed);
        assert_eq!(mono.next(), Some(1.0));
        assert!((mono.next().unwrap() - 0.1).abs() < 1e-6);
        assert_eq!(mono.next(), Some(1.0));
        let mut stereo = panned(pan, &[1.0, 1.0], 2);
        assert!((stereo.next().unwrap() - 0.1).abs() < 1e-6, "a frame's first channel is the left ear");
        assert_eq!(stereo.next(), Some(1.0));
    }
}
