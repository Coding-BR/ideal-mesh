#[path = "fixtures/fmp_rekey_scenario.rs"]
mod scenario;

use scenario::{
    Action as A, Adapter, Class, Completion, Counts, Decision, Delivery, Observation as O, Setup,
};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    Setup,
    Class,
    DuplicatePeer,
    Deadline,
    DroppedReachedLimiter,
    PendingChanged,
    ResponseChanged,
    MissingHeartbeat,
    PendingLimit,
}

struct Script {
    queue: VecDeque<(A, O)>,
    fault: Fault,
    triggered: bool,
    after_drop: bool,
}

fn delivered(peer: u8, decision: Decision, pending: Option<u64>, response: Option<Vec<u8>>) -> O {
    O::Delivered(Delivery {
        peer,
        class: Class::EstablishedLink,
        decision,
        pending_id: pending,
        response,
    })
}

fn counts(admitted: u32, rate_limit: u32) -> O {
    O::Counts(Counts {
        admitted,
        rate_limit,
        pending_limit: 0,
    })
}

fn completion() -> O {
    O::Completed(Completion {
        pending_resolved: true,
        hub_to_spoke_data: true,
        spoke_to_hub_data: true,
        hub_to_spoke_heartbeat: true,
        spoke_to_hub_heartbeat: true,
    })
}

impl Script {
    fn new(fault: Fault) -> Self {
        let mut queue = VecDeque::new();
        let mut push = |a, o| queue.push_back((a, o));
        let clock = |ms| A::SetClocks {
            bucket_ms: ms,
            retry_ms: ms,
        };
        push(
            A::Prepare,
            O::Ready(Setup {
                aged_link_sides: 6,
                hub_initiates: false,
                rx_loop_running: false,
                bucket_burst: 1,
                bucket_rate_per_second: 1,
                isolated_clocks: true,
            }),
        );
        push(clock(0), O::ClockSet);
        push(A::Counts, counts(0, 0));
        push(
            A::DeliverInitial,
            delivered(2, Decision::Admitted, Some(42), Some(vec![7, 8])),
        );
        push(
            A::DeliverInitial,
            delivered(3, Decision::RateLimit, None, None),
        );
        push(
            A::DeliverInitial,
            delivered(1, Decision::RateLimit, None, None),
        );
        push(A::Counts, counts(1, 2));
        push(
            A::SetClocks {
                bucket_ms: 0,
                retry_ms: 1000,
            },
            O::ClockSet,
        );
        push(
            A::Retry {
                peer: 2,
                retry_ms: 1000,
            },
            O::Sent {
                peer: 2,
                count: 1,
                ordinal: 1,
                next_deadline_ms: 3000,
            },
        );
        push(A::DropQueued { peer: 2 }, O::Dropped { count: 1 });
        push(A::Counts, counts(1, 2));
        push(clock(2000), O::ClockSet);
        push(
            A::Retry {
                peer: 3,
                retry_ms: 2000,
            },
            O::Sent {
                peer: 3,
                count: 1,
                ordinal: 1,
                next_deadline_ms: 4000,
            },
        );
        push(
            A::DeliverRetry { peer: 3 },
            delivered(3, Decision::Admitted, Some(43), Some(vec![9])),
        );
        push(A::Counts, counts(2, 2));
        push(A::CompleteAndExchange { peer: 3 }, completion());
        push(clock(3000), O::ClockSet);
        push(
            A::Retry {
                peer: 2,
                retry_ms: 3000,
            },
            O::Sent {
                peer: 2,
                count: 1,
                ordinal: 2,
                next_deadline_ms: 7000,
            },
        );
        push(
            A::DeliverRetry { peer: 2 },
            delivered(2, Decision::Admitted, Some(42), Some(vec![7, 8])),
        );
        push(A::Counts, counts(3, 2));
        push(A::CompleteAndExchange { peer: 2 }, completion());
        push(clock(4000), O::ClockSet);
        push(
            A::Retry {
                peer: 1,
                retry_ms: 4000,
            },
            O::Sent {
                peer: 1,
                count: 1,
                ordinal: 1,
                next_deadline_ms: 6000,
            },
        );
        push(
            A::DeliverRetry { peer: 1 },
            delivered(1, Decision::Admitted, Some(44), Some(vec![10])),
        );
        push(A::Counts, counts(4, 2));
        push(A::CompleteAndExchange { peer: 1 }, completion());
        Self {
            queue,
            fault,
            triggered: false,
            after_drop: false,
        }
    }
}

impl Adapter for Script {
    fn perform(&mut self, action: A) -> Result<O, String> {
        let (expected, mut observation) = self.queue.pop_front().ok_or("ação extra")?;
        if action != expected {
            return Err("ordem de ações divergente".into());
        }
        if matches!(action, A::DropQueued { .. }) {
            self.after_drop = true;
        }
        let injected = match (&mut observation, self.fault) {
            (O::Ready(s), Fault::Setup) => {
                s.isolated_clocks = false;
                true
            }
            (O::Delivered(d), Fault::Class) => {
                d.class = Class::Stranger;
                true
            }
            (O::Delivered(d), Fault::DuplicatePeer) if matches!(action, A::DeliverInitial) => {
                d.peer = 2;
                true
            }
            (
                O::Sent {
                    next_deadline_ms, ..
                },
                Fault::Deadline,
            ) => {
                *next_deadline_ms += 1;
                true
            }
            (O::Counts(c), Fault::DroppedReachedLimiter) if self.after_drop => {
                c.rate_limit += 1;
                true
            }
            (O::Delivered(d), Fault::PendingChanged) if action == (A::DeliverRetry { peer: 2 }) => {
                d.pending_id = Some(99);
                true
            }
            (O::Delivered(d), Fault::ResponseChanged)
                if action == (A::DeliverRetry { peer: 2 }) =>
            {
                d.response = Some(vec![0]);
                true
            }
            (O::Completed(c), Fault::MissingHeartbeat) => {
                c.spoke_to_hub_heartbeat = false;
                true
            }
            (O::Delivered(d), Fault::PendingLimit) if d.decision == Decision::RateLimit => {
                d.decision = Decision::PendingLimit;
                true
            }
            _ => false,
        };
        self.triggered |= injected;
        Ok(observation)
    }
}

#[test]
fn executes_the_complete_schedule_with_dynamic_peer_roles() {
    let mut script = Script::new(Fault::None);
    scenario::run(&mut script).unwrap();
    assert!(script.queue.is_empty());
}

#[test]
fn rejects_inconsistent_observations() {
    for fault in [
        Fault::Setup,
        Fault::Class,
        Fault::DuplicatePeer,
        Fault::Deadline,
        Fault::DroppedReachedLimiter,
        Fault::PendingChanged,
        Fault::ResponseChanged,
        Fault::MissingHeartbeat,
        Fault::PendingLimit,
    ] {
        let mut script = Script::new(fault);
        assert!(scenario::run(&mut script).is_err());
        assert!(script.triggered);
    }
}
