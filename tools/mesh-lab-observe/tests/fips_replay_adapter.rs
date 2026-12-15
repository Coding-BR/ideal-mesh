extern crate self as fips;

#[path = "fixtures/replay_bitmap_model.rs"]
mod bitmap;
#[path = "../experiments/p491/fips_replay.rs"]
mod candidate_tests;
mod conformance {
    pub trait ReplayState {
        fn check(&self, counter: u64) -> bool;
        fn accept(&mut self, counter: u64);
    }
}

use std::cell::Cell;

thread_local! {
    static CURRENT_FAULT: Cell<bitmap::Fault> = const { Cell::new(bitmap::Fault::None) };
}

pub mod noise {
    use super::{CURRENT_FAULT, bitmap::Bitmap, conformance::ReplayState};

    pub const REPLAY_WINDOW_SIZE: usize = 2048;

    pub struct ReplayWindow(Bitmap);

    impl Default for ReplayWindow {
        fn default() -> Self {
            Self::new()
        }
    }

    impl ReplayWindow {
        pub fn new() -> Self {
            Self(CURRENT_FAULT.with(|fault| Bitmap::new(fault.get())))
        }

        pub fn check(&self, counter: u64) -> bool {
            counter != u64::MAX && self.0.check(counter)
        }

        pub fn accept(&mut self, counter: u64) {
            self.0.accept(counter);
        }
    }
}

#[test]
fn candidate_tests_detect_synthetic_narrowing_faults() {
    for (fault, test) in [
        (
            bitmap::Fault::Check,
            candidate_tests::rejects_old_counter_after_large_advance as fn(),
        ),
        (
            bitmap::Fault::Advance,
            candidate_tests::large_advance_clears_previous_bits as fn(),
        ),
    ] {
        CURRENT_FAULT.with(|current| current.set(fault));
        let result = std::panic::catch_unwind(test);
        CURRENT_FAULT.with(|current| current.set(bitmap::Fault::None));
        assert!(result.is_err());
    }
}
