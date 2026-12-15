use serde_json::Value;
use std::collections::BTreeSet;

pub trait ReplayState {
    fn check(&self, counter: u64) -> bool;
    fn accept(&mut self, counter: u64);
}

#[derive(Debug, PartialEq, Eq)]
pub struct Mismatch {
    pub case: String,
    pub step: usize,
    pub counter: u64,
    pub expected: bool,
    pub observed: bool,
}

enum Operation {
    Check(u64, bool),
    Accept(u64),
}

pub fn run<T: ReplayState>(
    fixture: &Value,
    mut create: impl FnMut() -> T,
) -> Result<Vec<Mismatch>, String> {
    let checked = match (fixture["schema"].as_u64(), fixture["kind"].as_str()) {
        (Some(1), Some("p292-fips-replay-state-vectors")) => false,
        (Some(2), Some("p292-fips-replay-checked-vectors")) => true,
        _ => return Err("cabeçalho de vetores inválido".into()),
    };
    if fixture["window"] != 2048 {
        return Err("cabeçalho de vetores inválido".into());
    }
    let cases = fixture["cases"]
        .as_array()
        .ok_or("lista de casos inválida")?;
    if cases.is_empty() {
        return Err("lista de casos vazia".into());
    }
    let mut ids = BTreeSet::new();
    let mut parsed = Vec::new();
    for case in cases {
        let id = case["id"].as_str().ok_or("identificador inválido")?;
        if id.is_empty() || !ids.insert(id) {
            return Err("identificador vazio ou duplicado".into());
        }
        let steps = case["steps"].as_array().ok_or("etapas inválidas")?;
        if steps.is_empty() {
            return Err("caso sem etapas".into());
        }
        let mut operations = Vec::new();
        let mut checks = 0usize;
        let mut previous_check = None;
        for step in steps {
            let text = step["counter"].as_str().ok_or("contador inválido")?;
            let counter = text
                .parse::<u64>()
                .map_err(|_| "contador fora do intervalo")?;
            if counter.to_string() != text {
                return Err("contador decimal não canônico".into());
            }
            let operation = match step["op"].as_str() {
                Some("check") => {
                    checks += 1;
                    let expected = step["expected"]
                        .as_bool()
                        .ok_or("resultado esperado inválido")?;
                    if checked && counter == u64::MAX && expected {
                        return Err("contador reservado não pode ser aceito".into());
                    }
                    previous_check = Some((counter, expected));
                    Operation::Check(counter, expected)
                }
                Some("accept") if step.get("expected").is_none() => {
                    if checked && previous_check != Some((counter, true)) {
                        return Err("accept exige check positivo imediatamente anterior".into());
                    }
                    previous_check = None;
                    Operation::Accept(counter)
                }
                _ => return Err("operação inválida".into()),
            };
            operations.push(operation);
        }
        if checks == 0 {
            return Err("caso sem verificações".into());
        }
        parsed.push((id, operations));
    }

    let mut mismatches = Vec::new();
    for (id, operations) in parsed {
        let mut state = create();
        for (step, operation) in operations.into_iter().enumerate() {
            match operation {
                Operation::Check(counter, expected) => {
                    let observed = state.check(counter);
                    if observed != expected {
                        mismatches.push(Mismatch {
                            case: id.to_owned(),
                            step,
                            counter,
                            expected,
                            observed,
                        });
                    }
                }
                Operation::Accept(counter) => {
                    if checked && !state.check(counter) {
                        mismatches.push(Mismatch {
                            case: id.to_owned(),
                            step,
                            counter,
                            expected: true,
                            observed: false,
                        });
                    } else {
                        state.accept(counter);
                    }
                }
            }
        }
    }
    Ok(mismatches)
}
