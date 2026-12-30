//! Informational cost of the hot read paths that run on every Today,
//! lecture page and progress render.
//! Run with: cargo test --release -p steps-app stats::perf -- --ignored --nocapture
//! Timings on a hosted Linux runner are not phone timings.
//! Adapted from batna-app main: crates/app/src/stats/perf.rs.

use std::time::Instant;

use steps_core::review::{ReviewEvent, StudyStore};

use super::StudyData;
use crate::content::Library;

/// An empty review log: only the content side of the load is measured.
struct Empty;

impl StudyStore for Empty {
    fn record(&mut self, _event: ReviewEvent) {}
    fn due(&self, _now_ms: i64) -> Vec<String> {
        Vec::new()
    }
    fn is_new(&self, _item_id: &str) -> bool {
        true
    }
    fn is_hidden(&self, _item_id: &str) -> bool {
        false
    }
    fn next_due_ms(&self, _now_ms: i64) -> Option<i64> {
        None
    }
}

fn median_us(mut samples: Vec<u128>) -> u128 {
    samples.sort_unstable();
    samples[samples.len() / 2]
}

#[test]
#[ignore = "informational performance baseline, no hosted-runner timing gate"]
fn profile_hot_read_paths() {
    let started = Instant::now();
    let lib = Library::get();
    println!(
        "PERF library_open_ms={} lectures={} items={}",
        started.elapsed().as_millis(),
        lib.lectures.len(),
        lib.lectures.values().map(|l| l.items.len()).sum::<usize>()
    );
    let (mut load, mut eq, mut stats) = (Vec::new(), Vec::new(), Vec::new());
    let first = StudyData::load(&Empty);
    for _ in 0..15 {
        let t = Instant::now();
        let mut data = StudyData::load(&Empty);
        load.push(t.elapsed().as_micros());
        // Each load reads the clock; line it up so the props compare is
        // the whole comparison a re-render makes.
        data.clock = first.clock;
        let t = Instant::now();
        let same = data == first;
        eq.push(t.elapsed().as_micros());
        assert!(same);
        let t = Instant::now();
        std::hint::black_box(data.stats());
        stats.push(t.elapsed().as_micros());
    }
    println!(
        "PERF study_data_load_us={} study_data_eq_us={} lecture_stats_us={}",
        median_us(load),
        median_us(eq),
        median_us(stats)
    );
}
