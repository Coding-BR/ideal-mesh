use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Prepare,
    SetClocks { bucket_ms: u64, retry_ms: u64 },
    DeliverInitial,
    Retry { peer: u8, retry_ms: u64 },
    DropQueued { peer: u8 },
    DeliverRetry { peer: u8 },
    CompleteAndExchange { peer: u8 },
    Counts,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Setup {
    pub aged_link_sides: u8,
    pub hub_initiates: bool,
    pub rx_loop_running: bool,
    pub bucket_burst: u32,
    pub bucket_rate_per_second: u32,
    pub isolated_clocks: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    EstablishedLink,
    Stranger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    Admitted,
    RateLimit,
    PendingLimit,
}

#[derive(Clone)]
pub struct Delivery {
    pub peer: u8,
    pub class: Class,
    pub decision: Decision,
    pub pending_id: Option<u64>,
    pub response: Option<Vec<u8>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    pub admitted: u32,
    pub rate_limit: u32,
    pub pending_limit: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Completion {
    pub pending_resolved: bool,
    pub hub_to_spoke_data: bool,
    pub spoke_to_hub_data: bool,
    pub hub_to_spoke_heartbeat: bool,
    pub spoke_to_hub_heartbeat: bool,
}

pub enum Observation {
    Ready(Setup),
    ClockSet,
    Delivered(Delivery),
    Sent {
        peer: u8,
        count: u32,
        ordinal: u32,
        next_deadline_ms: u64,
    },
    Dropped {
        count: u32,
    },
    Completed(Completion),
    Counts(Counts),
}

pub trait Adapter {
    fn perform(&mut self, action: Action) -> Result<Observation, String>;
}

fn call(adapter: &mut impl Adapter, action: Action) -> Result<Observation, String> {
    adapter
        .perform(action)
        .map_err(|e| format!("{action:?}: {e}"))
}

fn require(condition: bool, message: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn clocks(adapter: &mut impl Adapter, bucket_ms: u64, retry_ms: u64) -> Result<(), String> {
    require(
        matches!(
            call(
                adapter,
                Action::SetClocks {
                    bucket_ms,
                    retry_ms
                }
            )?,
            Observation::ClockSet
        ),
        "relógios não confirmados",
    )
}

fn counts(adapter: &mut impl Adapter, admitted: u32, rate_limit: u32) -> Result<(), String> {
    let expected = Counts {
        admitted,
        rate_limit,
        pending_limit: 0,
    };
    require(
        matches!(call(adapter, Action::Counts)?, Observation::Counts(actual) if actual == expected),
        "deltas do limiter divergentes",
    )
}

fn delivery(adapter: &mut impl Adapter, action: Action) -> Result<Delivery, String> {
    match call(adapter, action)? {
        Observation::Delivered(d) if d.class == Class::EstablishedLink => Ok(d),
        _ => Err(format!("{action:?}: entrega sem classe EstablishedLink")),
    }
}

fn retry(
    adapter: &mut impl Adapter,
    peer: u8,
    bucket_ms: u64,
    ms: u64,
    ordinal: u32,
) -> Result<(), String> {
    clocks(adapter, bucket_ms, ms)?;
    let deadline = ms + (1000u64 << ordinal);
    require(
        matches!(call(adapter, Action::Retry { peer, retry_ms: ms })?,
        Observation::Sent { peer: p, count: 1, ordinal: n, next_deadline_ms }
            if p == peer && n == ordinal && next_deadline_ms == deadline),
        "envio ou deadline de retry divergente",
    )
}

fn admitted(adapter: &mut impl Adapter, peer: u8) -> Result<(u64, Vec<u8>), String> {
    let d = delivery(adapter, Action::DeliverRetry { peer })?;
    require(
        d.peer == peer && d.decision == Decision::Admitted,
        "retry não admitido",
    )?;
    let pending = d.pending_id.ok_or("retry sem pending")?;
    let response = d
        .response
        .filter(|r| !r.is_empty())
        .ok_or("retry sem resposta")?;
    Ok((pending, response))
}

fn complete(adapter: &mut impl Adapter, peer: u8) -> Result<(), String> {
    let expected = Completion {
        pending_resolved: true,
        hub_to_spoke_data: true,
        spoke_to_hub_data: true,
        hub_to_spoke_heartbeat: true,
        spoke_to_hub_heartbeat: true,
    };
    require(
        matches!(call(adapter, Action::CompleteAndExchange { peer })?,
        Observation::Completed(actual) if actual == expected),
        "cutover ou tráfego incompleto",
    )
}

pub fn run(adapter: &mut impl Adapter) -> Result<(), String> {
    let expected = Setup {
        aged_link_sides: 6,
        hub_initiates: false,
        rx_loop_running: false,
        bucket_burst: 1,
        bucket_rate_per_second: 1,
        isolated_clocks: true,
    };
    require(
        matches!(call(adapter, Action::Prepare)?, Observation::Ready(s) if s == expected),
        "precondições da bancada de teste divergentes",
    )?;
    clocks(adapter, 0, 0)?;
    counts(adapter, 0, 0)?;
    let mut peers = Vec::new();
    let mut seen = BTreeSet::new();
    let mut first_pending = None;
    let mut first_response = None;
    for index in 0..3 {
        let d = delivery(adapter, Action::DeliverInitial)?;
        require(
            (1..=3).contains(&d.peer) && seen.insert(d.peer),
            "spoke inválido ou repetido",
        )?;
        if index == 0 {
            require(d.decision == Decision::Admitted, "primeiro msg1 recusado")?;
            first_pending = Some(d.pending_id.ok_or("primeiro msg1 sem pending")?);
            first_response = Some(
                d.response
                    .filter(|r| !r.is_empty())
                    .ok_or("primeiro msg1 sem msg2")?,
            );
        } else {
            require(
                d.decision == Decision::RateLimit && d.pending_id.is_none() && d.response.is_none(),
                "recusa inicial divergente",
            )?;
        }
        peers.push(d.peer);
    }
    let (a, b, c) = (peers[0], peers[1], peers[2]);
    counts(adapter, 1, 2)?;
    retry(adapter, a, 0, 1000, 1)?;
    require(
        matches!(
            call(adapter, Action::DropQueued { peer: a })?,
            Observation::Dropped { count: 1 }
        ),
        "perda pré-handler não confirmada",
    )?;
    counts(adapter, 1, 2)?;
    retry(adapter, b, 2000, 2000, 1)?;
    admitted(adapter, b)?;
    counts(adapter, 2, 2)?;
    complete(adapter, b)?;
    retry(adapter, a, 3000, 3000, 2)?;
    let (pending, response) = admitted(adapter, a)?;
    require(
        Some(pending) == first_pending && Some(&response) == first_response.as_ref(),
        "pending ou msg2 de A mudou",
    )?;
    counts(adapter, 3, 2)?;
    complete(adapter, a)?;
    retry(adapter, c, 4000, 4000, 1)?;
    admitted(adapter, c)?;
    counts(adapter, 4, 2)?;
    complete(adapter, c)?;
    Ok(())
}
