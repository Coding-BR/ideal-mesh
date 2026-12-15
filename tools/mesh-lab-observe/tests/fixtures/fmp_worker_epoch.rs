#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Session {
    pub peer: u8,
    pub transport: u8,
    pub index: u32,
    pub epoch: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Current,
    Previous,
    Stale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub slot: Slot,
    pub peer_touched: bool,
    pub route_changed: bool,
    pub dispatched: bool,
}

impl Observation {
    const fn for_slot(slot: Slot) -> Self {
        let accepted = !matches!(slot, Slot::Stale);
        Self {
            slot,
            peer_touched: accepted,
            route_changed: accepted,
            dispatched: accepted,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum Action {
    Install(Session),
    Rekey(Session),
    Disconnect,
    ExpirePrevious,
    BeginRxPacket,
    EndRxPacket,
    DispatchToWorker(Session),
    CompleteWorker,
    AuthenticateAndQueue(Session),
    DeliverQueued,
}

pub trait Adapter {
    // Enfileirar somente um resultado FMP autenticado da sessão indicada.
    // Usar endereço remoto sintético distinto para observar mudança de rota.
    fn apply(&mut self, action: Action) -> Result<Option<Observation>, String>;
}

struct Step {
    action: Action,
    expected: Option<Observation>,
}

const fn setup(action: Action) -> Step {
    Step {
        action,
        expected: None,
    }
}

const fn deliver(slot: Slot) -> Step {
    Step {
        action: Action::DeliverQueued,
        expected: Some(Observation::for_slot(slot)),
    }
}

const OLD: Session = Session {
    peer: 1,
    transport: 1,
    index: 42,
    epoch: 1,
};
const REUSED: Session = Session { epoch: 2, ..OLD };
const NEXT: Session = Session {
    index: 43,
    epoch: 2,
    ..OLD
};
const OTHER_PEER: Session = Session {
    peer: 2,
    epoch: 2,
    ..OLD
};
const OTHER_TRANSPORT: Session = Session {
    transport: 2,
    epoch: 2,
    ..OLD
};

struct Case {
    name: &'static str,
    steps: &'static [Step],
}

const CASES: &[Case] = &[
    Case {
        name: "reused-index",
        steps: &[
            setup(Action::Install(OLD)),
            setup(Action::DispatchToWorker(OLD)),
            setup(Action::BeginRxPacket),
            setup(Action::CompleteWorker),
            setup(Action::Disconnect),
            setup(Action::Install(REUSED)),
            setup(Action::EndRxPacket),
            deliver(Slot::Stale),
            setup(Action::AuthenticateAndQueue(REUSED)),
            deliver(Slot::Current),
        ],
    },
    Case {
        name: "worker-after-promotion",
        steps: &[
            setup(Action::Install(OLD)),
            setup(Action::DispatchToWorker(OLD)),
            setup(Action::BeginRxPacket),
            setup(Action::Disconnect),
            setup(Action::Install(REUSED)),
            setup(Action::CompleteWorker),
            setup(Action::EndRxPacket),
            deliver(Slot::Stale),
            setup(Action::AuthenticateAndQueue(REUSED)),
            deliver(Slot::Current),
        ],
    },
    Case {
        name: "drain-and-expire",
        steps: &[
            setup(Action::Install(OLD)),
            setup(Action::AuthenticateAndQueue(OLD)),
            setup(Action::Rekey(NEXT)),
            deliver(Slot::Previous),
            setup(Action::AuthenticateAndQueue(OLD)),
            setup(Action::ExpirePrevious),
            deliver(Slot::Stale),
            setup(Action::AuthenticateAndQueue(NEXT)),
            deliver(Slot::Current),
        ],
    },
    Case {
        name: "different-peer",
        steps: &[
            setup(Action::Install(OLD)),
            setup(Action::AuthenticateAndQueue(OLD)),
            setup(Action::Install(OTHER_PEER)),
            deliver(Slot::Stale),
        ],
    },
    Case {
        name: "different-transport",
        steps: &[
            setup(Action::Install(OLD)),
            setup(Action::AuthenticateAndQueue(OLD)),
            setup(Action::Install(OTHER_TRANSPORT)),
            deliver(Slot::Stale),
        ],
    },
];

#[derive(Debug)]
pub struct Mismatch {
    pub case: &'static str,
    pub step: usize,
    pub expected: Option<Observation>,
    pub observed: Option<Observation>,
}

pub fn run<T: Adapter>(mut create: impl FnMut() -> T) -> Result<Vec<Mismatch>, String> {
    let mut mismatches = Vec::new();
    for case in CASES {
        let mut adapter = create();
        for (step, entry) in case.steps.iter().enumerate() {
            let observed = adapter
                .apply(entry.action)
                .map_err(|e| format!("{} etapa {step}: {e}", case.name))?;
            if observed != entry.expected {
                mismatches.push(Mismatch {
                    case: case.name,
                    step,
                    expected: entry.expected,
                    observed,
                });
            }
        }
    }
    Ok(mismatches)
}
