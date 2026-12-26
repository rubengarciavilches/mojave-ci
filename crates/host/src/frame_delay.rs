use std::collections::VecDeque;
use std::time::Instant;

/// The input-to-present delays: each frame's poll by its Present's number, until the backend has
/// carried that Present out.
#[derive(Default)]
pub(super) struct Delays {
    /// (the frame's Present number, when its controls were polled), oldest first.
    waiting: VecDeque<(u32, Instant)>,
    /// The delays measured since the last summary, microseconds.
    since: Vec<u64>,
}

impl Delays {
    /// A frame: its Present's number and its poll (if it polled); `shown` the last Present the
    /// backend carried out by now. Answers that frame's delay when its poll is known (each frame's
    /// once: the frames between two looks are skipped).
    pub(super) fn frame(
        &mut self,
        present: u32,
        polled: Option<Instant>,
        shown: Option<(u32, Instant)>,
    ) -> Option<u64> {
        if let Some(at) = polled {
            if self.waiting.back().map_or(true, |&(p, _)| p != present) {
                self.waiting.push_back((present, at));
                if self.waiting.len() > 8 {
                    self.waiting.pop_front();
                }
            }
        }
        let (shown, at) = shown?;
        let mut delay = None;
        while let Some(&(p, polled)) = self.waiting.front() {
            if p > shown {
                break;
            }
            self.waiting.pop_front();
            if p == shown {
                let us = at.saturating_duration_since(polled).as_micros() as u64;
                self.since.push(us);
                delay = Some(us);
            }
        }
        delay
    }

    /// Count, median and 95th percentile in microseconds since the previous summary.
    pub(super) fn summary(&mut self) -> Option<(usize, u64, u64)> {
        let n = self.since.len();
        let result = percentiles(&mut self.since);
        self.since.clear();
        result.map(|(p50, p95)| (n, p50, p95))
    }
}

/// The median and the 95th percentile of `delays` (sorted here); none for no delays.
fn percentiles(delays: &mut [u64]) -> Option<(u64, u64)> {
    if delays.is_empty() {
        return None;
    }
    delays.sort_unstable();
    let at = |q: f64| delays[((delays.len() - 1) as f64 * q).round() as usize];
    Some((at(0.5), at(0.95)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// Each frame's delay runs from its poll to its own Present carried out, matched by number,
    /// also when the backend is a frame behind; frames between two looks are skipped, and a frame
    /// that did not poll has none.
    #[test]
    fn a_frame_s_delay_runs_from_its_poll_to_its_present_carried_out() {
        let t0 = Instant::now();
        let ms = |n: u64| t0 + Duration::from_millis(n);
        let mut d = Delays::default();
        // Frame 1 polls at 0 and presents; nothing carried out yet.
        assert_eq!(d.frame(1, Some(ms(0)), None), None);
        // Frame 2 polls at 10; Present 1 was carried out at 12.
        assert_eq!(d.frame(2, Some(ms(10)), Some((1, ms(12)))), Some(12_000));
        // Frame 3 polls at 20; Present 3 (and 2 before it) carried out at 26: frame 3's delay.
        assert_eq!(d.frame(3, Some(ms(20)), Some((3, ms(26)))), Some(6_000));
        // Frame 4 did not poll: no delay for it when its Present is carried out.
        assert_eq!(d.frame(4, None, Some((4, ms(35)))), None);
        assert_eq!(d.since, vec![12_000, 6_000]);
    }

    #[test]
    fn the_percentiles_are_the_median_and_the_95th() {
        assert_eq!(percentiles(&mut []), None);
        let mut v: Vec<u64> = (1..=100).rev().collect();
        assert_eq!(percentiles(&mut v), Some((51, 95)));
        assert_eq!(percentiles(&mut [7]), Some((7, 7)));
    }

    #[test]
    fn a_summary_starts_a_fresh_interval() {
        let mut delays = Delays::default();
        delays.since.extend([1_000, 7_000, 2_000]);
        assert_eq!(delays.summary(), Some((3, 2_000, 7_000)));
        assert_eq!(delays.summary(), None);
    }
}
