use std::{collections::BTreeSet, fmt::Write};

const WINDOW: u64 = 2048;
const BIG: u64 = (1u64 << 32) + 1;

#[derive(Clone, Copy)]
enum Step {
    Check(u64),
    Accept(u64),
}

use Step::{Accept as A, Check as C};

const CASES: &[(&str, &[Step])] = &[
    (
        "boundary-and-duplicates",
        &[
            C(0),
            A(0),
            C(0),
            C(2048),
            A(2048),
            C(0),
            C(1),
            A(1),
            C(1),
            C(2048),
            C(2049),
        ],
    ),
    (
        "check-large-distance",
        &[
            C(0),
            A(0),
            C(2048),
            A(2048),
            C(BIG),
            A(BIG),
            C(0),
            C(BIG - 1),
            C(BIG),
        ],
    ),
    (
        "advance-large-distance",
        &[
            C(0),
            A(0),
            C(BIG),
            A(BIG),
            C(BIG - 1),
            A(BIG - 1),
            C(BIG - 1),
            C(0),
        ],
    ),
    (
        "u64-boundary",
        &[
            C(u64::MAX),
            C(u64::MAX - 1),
            A(u64::MAX - 1),
            C(u64::MAX),
            C(u64::MAX - 2048),
            C(u64::MAX - 2049),
            C(u64::MAX - 2048),
            A(u64::MAX - 2048),
            C(u64::MAX - 2048),
            C(0),
        ],
    ),
];

#[derive(Default)]
struct Window {
    highest: Option<u64>,
    seen: BTreeSet<u64>,
}

impl Window {
    fn check(&self, counter: u64) -> bool {
        if counter == u64::MAX {
            return false;
        }
        match self.highest {
            None => true,
            Some(highest) if counter > highest => true,
            Some(highest) => highest - counter < WINDOW && !self.seen.contains(&counter),
        }
    }

    fn accept(&mut self, counter: u64) {
        assert!(self.check(counter), "accept fora do contrato");
        let highest = self.highest.map_or(counter, |h| h.max(counter));
        self.highest = Some(highest);
        self.seen.retain(|seen| highest - *seen < WINDOW);
        self.seen.insert(counter);
    }
}

pub fn render() -> String {
    let mut out = String::new();
    writeln!(out, "{{").unwrap();
    writeln!(out, "  \"schema\": 2,").unwrap();
    writeln!(out, "  \"kind\": \"p292-fips-replay-checked-vectors\",").unwrap();
    writeln!(out, "  \"window\": {WINDOW},").unwrap();
    writeln!(out, "  \"cases\": [").unwrap();
    for (index, (name, steps)) in CASES.iter().enumerate() {
        writeln!(out, "    {{\"id\": \"{name}\", \"steps\": [").unwrap();
        let mut window = Window::default();
        let mut previous = None;
        for (step_index, step) in steps.iter().enumerate() {
            let separator = if step_index + 1 == steps.len() {
                ""
            } else {
                ","
            };
            match *step {
                C(counter) => {
                    let expected = window.check(counter);
                    previous = Some((counter, expected));
                    writeln!(out, "      {{\"op\": \"check\", \"counter\": \"{counter}\", \"expected\": {expected}}}{separator}").unwrap();
                }
                A(counter) => {
                    assert_eq!(previous, Some((counter, true)));
                    window.accept(counter);
                    previous = None;
                    writeln!(
                        out,
                        "      {{\"op\": \"accept\", \"counter\": \"{counter}\"}}{separator}"
                    )
                    .unwrap();
                }
            }
        }
        let separator = if index + 1 == CASES.len() { "" } else { "," };
        writeln!(out, "    ]}}{separator}").unwrap();
    }
    writeln!(out, "  ]").unwrap();
    writeln!(out, "}}").unwrap();
    out
}

#[cfg(not(test))]
fn main() {
    print!("{}", render());
}
