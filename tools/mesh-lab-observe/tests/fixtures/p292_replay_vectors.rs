use std::{collections::BTreeSet, fmt::Write};

const WINDOW: u64 = 2048;
const BIG: u64 = (1u64 << 32) + 1;

#[derive(Clone, Copy)]
enum Step {
    Check(u64),
    Accept(u64),
}

use Step::{Accept, Check};

struct Case {
    name: &'static str,
    steps: &'static [Step],
}

const CASES: &[Case] = &[
    Case {
        name: "boundary-and-duplicates",
        steps: &[
            Check(0),
            Accept(0),
            Check(0),
            Accept(2048),
            Check(0),
            Check(1),
            Accept(1),
            Check(1),
            Check(2048),
            Check(2049),
        ],
    },
    Case {
        name: "check-large-distance",
        steps: &[
            Accept(0),
            Accept(2048),
            Accept(BIG),
            Check(0),
            Check(BIG - 1),
            Check(BIG),
        ],
    },
    Case {
        name: "advance-large-distance",
        steps: &[
            Accept(0),
            Accept(BIG),
            Check(BIG - 1),
            Check(0),
            Accept(BIG - 1),
            Check(BIG - 1),
        ],
    },
    Case {
        name: "direct-stale-accept",
        steps: &[
            Accept(0),
            Accept(2048),
            Accept(BIG),
            Check(BIG - 1),
            Accept(0),
            Check(BIG - 1),
            Check(BIG),
            Check(0),
        ],
    },
    Case {
        name: "u64-boundary",
        steps: &[
            Accept(u64::MAX),
            Check(u64::MAX),
            Check(u64::MAX - 2047),
            Check(u64::MAX - 2048),
            Accept(u64::MAX - 2047),
            Check(u64::MAX - 2047),
            Accept(0),
            Check(u64::MAX - 2047),
        ],
    },
];

#[derive(Default)]
struct Window {
    highest: Option<u64>,
    seen: BTreeSet<u64>,
}

impl Window {
    fn check(&self, counter: u64) -> bool {
        match self.highest {
            None => true,
            Some(highest) if counter > highest => true,
            Some(highest) => highest - counter < WINDOW && !self.seen.contains(&counter),
        }
    }

    fn accept(&mut self, counter: u64) {
        let highest = self.highest.map_or(counter, |h| h.max(counter));
        self.highest = Some(highest);
        self.seen.retain(|seen| highest - *seen < WINDOW);
        if highest - counter < WINDOW {
            self.seen.insert(counter);
        }
    }
}

pub fn render() -> String {
    let mut output = String::new();
    writeln!(output, "{{").unwrap();
    writeln!(output, "  \"schema\": 1,").unwrap();
    writeln!(output, "  \"kind\": \"p292-fips-replay-state-vectors\",").unwrap();
    writeln!(output, "  \"window\": {WINDOW},").unwrap();
    writeln!(output, "  \"cases\": [").unwrap();
    for (case_index, case) in CASES.iter().enumerate() {
        writeln!(output, "    {{\"id\": \"{}\", \"steps\": [", case.name).unwrap();
        let mut window = Window::default();
        for (index, step) in case.steps.iter().enumerate() {
            let separator = if index + 1 == case.steps.len() {
                ""
            } else {
                ","
            };
            match *step {
                Check(counter) => {
                    let expected = window.check(counter);
                    writeln!(output, "      {{\"op\": \"check\", \"counter\": \"{counter}\", \"expected\": {expected}}}{separator}").unwrap();
                }
                Accept(counter) => {
                    window.accept(counter);
                    writeln!(
                        output,
                        "      {{\"op\": \"accept\", \"counter\": \"{counter}\"}}{separator}"
                    )
                    .unwrap();
                }
            }
        }
        let separator = if case_index + 1 == CASES.len() {
            ""
        } else {
            ","
        };
        writeln!(output, "    ]}}{separator}").unwrap();
    }
    writeln!(output, "  ]").unwrap();
    writeln!(output, "}}").unwrap();
    output
}

#[cfg(not(test))]
fn main() {
    print!("{}", render());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_matches_explicit_checks() {
        let expected: &[&[bool]] = &[
            &[true, false, false, true, false, false, true],
            &[false, true, false],
            &[true, false, false],
            &[true, true, false, false],
            &[false, true, false, false, false],
        ];
        for (case, expected) in CASES.iter().zip(expected) {
            let mut window = Window::default();
            let mut checks = Vec::new();
            for step in case.steps {
                match *step {
                    Check(counter) => checks.push(window.check(counter)),
                    Accept(counter) => window.accept(counter),
                }
            }
            assert_eq!(&checks, expected, "{}", case.name);
        }
    }
}
