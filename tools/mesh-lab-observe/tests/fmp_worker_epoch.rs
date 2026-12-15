#[path = "fixtures/fmp_worker_epoch.rs"]
mod scenario;

use scenario::{Action, Adapter, Observation, Session, Slot};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fault {
    None,
    IndexOnly,
    DropAll,
}

struct Model {
    current: Option<Session>,
    previous: Option<Session>,
    queued: Option<Session>,
    worker_job: Option<Session>,
    rx_busy: bool,
    fault: Fault,
}

impl Model {
    fn new(fault: Fault) -> Self {
        Self {
            current: None,
            previous: None,
            queued: None,
            worker_job: None,
            rx_busy: false,
            fault,
        }
    }

    fn matches(&self, session: Option<Session>, frame: Session) -> bool {
        session.is_some_and(|s| match self.fault {
            Fault::None => s == frame,
            Fault::IndexOnly => s.peer == frame.peer && s.index == frame.index,
            Fault::DropAll => false,
        })
    }
}

impl Adapter for Model {
    fn apply(&mut self, action: Action) -> Result<Option<Observation>, String> {
        match action {
            Action::Install(session) => {
                self.current = Some(session);
                self.previous = None;
            }
            Action::Rekey(session) => {
                self.previous = self.current.replace(session);
            }
            Action::Disconnect => {
                self.current = None;
                self.previous = None;
            }
            Action::ExpirePrevious => self.previous = None,
            Action::BeginRxPacket => {
                if self.rx_busy {
                    return Err("RX já processa um pacote".into());
                }
                self.rx_busy = true;
            }
            Action::EndRxPacket => {
                if !self.rx_busy {
                    return Err("RX não processa um pacote".into());
                }
                self.rx_busy = false;
            }
            Action::DispatchToWorker(session) => {
                if self.worker_job.is_some()
                    || (self.current != Some(session) && self.previous != Some(session))
                {
                    return Err("sessão indisponível para despacho".into());
                }
                self.worker_job = Some(session);
            }
            Action::CompleteWorker => {
                if self.queued.is_some() {
                    return Err("resultado anterior ainda pendente".into());
                }
                self.queued = Some(self.worker_job.take().ok_or("worker sem job")?);
            }
            Action::AuthenticateAndQueue(session) => {
                if self.queued.is_some()
                    || (self.current != Some(session) && self.previous != Some(session))
                {
                    return Err("sessão indisponível para fila".into());
                }
                self.queued = Some(session);
            }
            Action::DeliverQueued => {
                if self.rx_busy {
                    return Err("RX ocupado não consome fallback".into());
                }
                let frame = self.queued.take().ok_or("fila vazia")?;
                let slot = if self.matches(self.current, frame) {
                    Slot::Current
                } else if self.matches(self.previous, frame) {
                    Slot::Previous
                } else {
                    Slot::Stale
                };
                let accepted = slot != Slot::Stale;
                return Ok(Some(Observation {
                    slot,
                    peer_touched: accepted,
                    route_changed: accepted,
                    dispatched: accepted,
                }));
            }
        }
        Ok(None)
    }
}

#[test]
fn current_previous_and_stale_results_are_distinguished() {
    let mismatches = scenario::run(|| Model::new(Fault::None)).unwrap();
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn detects_index_only_and_drop_all_controls() {
    let index_only = scenario::run(|| Model::new(Fault::IndexOnly)).unwrap();
    assert!(
        index_only
            .iter()
            .all(|m| m.step > 0 && m.expected != m.observed)
    );
    for case in [
        "reused-index",
        "worker-after-promotion",
        "different-transport",
    ] {
        assert!(index_only.iter().any(|m| m.case == case), "{index_only:?}");
    }
    let drop_all = scenario::run(|| Model::new(Fault::DropAll)).unwrap();
    for case in ["reused-index", "drain-and-expire"] {
        assert!(drop_all.iter().any(|m| m.case == case), "{drop_all:?}");
    }
}

#[test]
fn rx_cannot_consume_worker_result_during_packet_handler() {
    let session = Session {
        peer: 1,
        transport: 1,
        index: 42,
        epoch: 1,
    };
    let mut model = Model::new(Fault::None);
    for action in [
        Action::Install(session),
        Action::DispatchToWorker(session),
        Action::BeginRxPacket,
        Action::CompleteWorker,
    ] {
        assert_eq!(model.apply(action).unwrap(), None);
    }
    assert!(model.apply(Action::DeliverQueued).is_err());
    model.apply(Action::EndRxPacket).unwrap();
    assert_eq!(
        model.apply(Action::DeliverQueued).unwrap().unwrap().slot,
        Slot::Current
    );
}
