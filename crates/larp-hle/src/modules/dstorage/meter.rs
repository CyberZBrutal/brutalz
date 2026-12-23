//! `LARP_DSTORAGE_METER=1`: how long the title's real-time reads (its streamed textures and the
//! files it stands still for) take from Submit to the status entry it polls. Said in the log every
//! ten seconds, for all of the run so far. Off, it costs a load.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

/// Eight buckets for each doubling, from 1 us.
const STEPS: f64 = 8.0;
static BUCKETS: [AtomicU64; 256] = [const { AtomicU64::new(0) }; 256];
static SAID: AtomicU64 = AtomicU64::new(0);

fn start() -> Option<Instant> {
    static ON: OnceLock<Option<Instant>> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_DSTORAGE_METER").is_ok_and(|v| v.trim() == "1").then(Instant::now))
}

pub(super) fn now() -> Option<Instant> {
    start().map(|_| Instant::now())
}

pub(super) fn written(submitted: Option<Instant>) {
    let (Some(submitted), Some(start)) = (submitted, start()) else { return };
    let us = submitted.elapsed().as_micros().max(1) as f64;
    BUCKETS[((us.log2() * STEPS) as usize).min(BUCKETS.len() - 1)].fetch_add(1, Relaxed);
    let turn = start.elapsed().as_secs() / 10;
    if SAID.fetch_max(turn, Relaxed) < turn {
        let counts = BUCKETS.each_ref().map(|b| b.load(Relaxed));
        let ms = |share| percentile(&counts, share) / 1000.0;
        tracing::info!(
            "dstorage meter: {} real-time batches, ms from submit to status: median {:.2}, p95 {:.2}, p99 {:.2}",
            counts.iter().sum::<u64>(), ms(0.5), ms(0.95), ms(0.99)
        );
    }
}

/// In microseconds: the end of the bucket it is in.
fn percentile(counts: &[u64], share: f64) -> f64 {
    let mut left = (counts.iter().sum::<u64>() as f64 * share).ceil();
    for (i, &n) in counts.iter().enumerate() {
        left -= n as f64;
        if n != 0 && left <= 0.0 {
            return ((i + 1) as f64 / STEPS).exp2();
        }
    }
    0.0
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_percentile_is_the_end_of_its_bucket() {
        let mut counts = [0; 256];
        counts[80] = 90;
        counts[160] = 10;
        assert_eq!(super::percentile(&counts, 0.5), (81.0f64 / 8.0).exp2());
        assert_eq!(super::percentile(&counts, 0.95), (161.0f64 / 8.0).exp2());
        assert_eq!(super::percentile(&[0; 4], 0.5), 0.0);
    }
}
