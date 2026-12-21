//! Playout error histograms and per-viewer bandwidth statistics.

use super::{COUNT, Point, SECONDS, STEP_MS, Sample, Stream, Traffic, remotes};

const BUFFERS: [u16; 3] = [100, 120, 150];
const RENDERS_PER_TICK: u32 = 6;

#[derive(Default)]
struct Errors {
    bins: Vec<usize>,
    samples: usize,
}

impl Errors {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Euclidean millimeters are nonnegative and bounded by the continent diagonal"
    )]
    fn distance_mm(truth: Point, rendered: Point) -> usize {
        (truth.x - rendered.x).hypot(truth.z - rendered.z).round() as usize
    }

    fn record(&mut self, mm: usize) {
        if self.bins.len() <= mm {
            self.bins.resize(mm + 1, 0);
        }
        self.bins[mm] += 1;
        self.samples += 1;
    }

    fn percentile(&self, percent: usize) -> usize {
        let rank = (self.samples * percent).div_ceil(100);
        let mut seen = 0;
        for (error, count) in self.bins.iter().enumerate() {
            seen += count;
            if seen >= rank {
                return error;
            }
        }
        unreachable!("percentile outside histogram")
    }
}

// Compare identical target times for all buffers. The oracle linearly joins
// authoritative 10 Hz poses. Render at 60 Hz with no extrapolation: if the
// next sample has not arrived by playout, hold the most recent received pose.
fn measure(truth: &[Sample], stream: &Stream, slot: usize, summary: &mut Summary) {
    let track = &stream.tracks[slot];
    let mut left = 0;
    for (index, pair) in truth.windows(2).enumerate() {
        let tier = stream.nearby.get(index).map(|row| usize::from(!row[slot]));
        for sub in 0..RENDERS_PER_TICK {
            let fraction = f64::from(sub) / f64::from(RENDERS_PER_TICK);
            let target = pair[0].time + fraction * f64::from(STEP_MS);
            let actual = pair[0].pos.interpolate(pair[1].pos, fraction);
            while track.get(left + 1).is_some_and(|p| p.time <= target) {
                left += 1;
            }
            let past = track[left];
            // Even the shortest buffer exceeds the maximum one-way latency.
            assert!(past.arrival <= target + f64::from(BUFFERS[0]));
            for (buffer, delay) in BUFFERS.into_iter().enumerate() {
                let deadline = target + f64::from(delay);
                let rendered = match track.get(left + 1) {
                    Some(next) if next.arrival <= deadline => {
                        let t = (target - past.time) / (next.time - past.time);
                        past.pos.interpolate(next.pos, t)
                    }
                    _ => past.pos,
                };
                let mm = Errors::distance_mm(actual, rendered);
                summary.errors[buffer].record(mm);
                if let Some(tier) = tier {
                    summary.tiers[tier][buffer].record(mm);
                }
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Summary {
    total: Traffic,
    worst_stream: usize,
    pub(super) worst_inclusive: usize,
    errors: [Errors; 3],
    tiers: [[Errors; 3]; 2],
}

impl Summary {
    pub(super) fn add(&mut self, stream: &Stream, truth: &Stream, viewer: u8) {
        self.total.entry += stream.bytes.entry;
        self.total.stream += stream.bytes.stream;
        self.worst_stream = self.worst_stream.max(stream.bytes.stream);
        self.worst_inclusive = self
            .worst_inclusive
            .max(stream.bytes.entry + stream.bytes.stream);
        for slot in remotes(viewer) {
            let index = usize::from(slot);
            measure(&truth.tracks[index], stream, index, self);
        }
    }

    pub(super) fn report(&self, policy: &str) {
        let rate = |bytes: usize| {
            let divisor = COUNT * SECONDS;
            format!("{}.{:03}", bytes / divisor, bytes % divisor)
        };
        let peak = |bytes: usize| format!("{}.{}", bytes / SECONDS, bytes % SECONDS);
        println!(
            "{policy} | {} stream B + {} entry B | mean {} B/s | max {} B/s | including entry mean {} B/s, max {} B/s",
            self.total.stream,
            self.total.entry,
            rate(self.total.stream),
            peak(self.worst_stream),
            rate(self.total.entry + self.total.stream),
            peak(self.worst_inclusive)
        );
        println!("  Peers     Buffer   Samples    p50    p95    p99  mm");
        for (group, errors) in [
            ("all", &self.errors),
            ("near", &self.tiers[0]),
            ("distant", &self.tiers[1]),
        ] {
            if errors[0].samples == 0 {
                continue;
            }
            for (buffer, error) in BUFFERS.iter().zip(errors) {
                println!(
                    "  {group:<8} {buffer:>4} ms {:>9} {:>6} {:>6} {:>6}",
                    error.samples,
                    error.percentile(50),
                    error.percentile(95),
                    error.percentile(99)
                );
            }
        }
        if let Some((best, _)) = BUFFERS
            .iter()
            .zip(&self.errors)
            .min_by_key(|(delay, e)| (e.percentile(95), e.percentile(99), **delay))
        {
            println!("  Lowest p95 (ties by p99 then latency): {best} ms");
        }
    }
}
