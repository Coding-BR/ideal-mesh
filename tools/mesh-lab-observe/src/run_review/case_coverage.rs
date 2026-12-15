use super::{R, identifier};
use serde_json::{Value, json};
use std::collections::BTreeSet;

fn required(candidate: &str) -> R<[&'static str; 5]> {
    match candidate {
        "fips" => Ok([
            "P292-COM-01",
            "P292-COM-02",
            "P292-FIP-01",
            "P292-FIP-02",
            "P292-FIP-03",
        ]),
        "freenet" => Ok([
            "P292-COM-01",
            "P292-COM-02",
            "P292-FRE-01",
            "P292-FRE-02",
            "P292-FRE-03",
        ]),
        "rust-libp2p" => Ok([
            "P292-COM-01",
            "P292-COM-02",
            "P292-LIB-01",
            "P292-LIB-02",
            "P292-LIB-03",
        ]),
        _ => Err("candidato de cobertura inválido".into()),
    }
}

pub(super) fn validate(plan: &Value) -> R<()> {
    if plan["schema"] == 1 {
        return if plan.get("case_steps").is_none() {
            Ok(())
        } else {
            Err("schema 1 não declara cobertura de casos".into())
        };
    }
    let candidate = plan["profile"]["candidate"]
        .as_str()
        .ok_or("candidato inválido")?;
    let cases = plan["case_steps"]
        .as_object()
        .ok_or("mapa de casos inválido")?;
    let required = required(candidate)?;
    if cases.len() != required.len() || !required.iter().all(|id| cases.contains_key(*id)) {
        return Err("casos P292 ausentes ou desconhecidos".into());
    }
    let steps = plan["steps"].as_array().ok_or("etapas inválidas")?;
    let ids: BTreeSet<&str> = steps
        .iter()
        .filter_map(|step| step["id"].as_str())
        .collect();
    for mapping in cases.values() {
        let refs = mapping
            .as_array()
            .ok_or("referências de etapas inválidas")?;
        let mut seen = BTreeSet::new();
        if refs.is_empty()
            || refs.iter().any(|value| {
                !value
                    .as_str()
                    .is_some_and(|id| identifier(id) && ids.contains(id) && seen.insert(id))
            })
        {
            return Err("referência de etapa ausente ou duplicada".into());
        }
    }
    Ok(())
}

pub(super) fn report(plan: &Value, steps: &[Value], consistent: bool) -> Value {
    if plan["schema"] == 1 {
        return json!({"status": "not_assessed"});
    }
    let mut cases = serde_json::Map::new();
    let mut any_failed = false;
    let mut any_incomplete = false;
    for (id, refs) in plan["case_steps"].as_object().unwrap() {
        let mut failed = false;
        let mut incomplete = false;
        for reference in refs.as_array().unwrap() {
            match steps.iter().find(|step| step["id"] == *reference) {
                Some(step) => failed |= step["exit_code"].as_i64() != Some(0),
                None => incomplete = true,
            }
        }
        any_failed |= failed;
        any_incomplete |= incomplete;
        let status = if !consistent {
            "inconsistent"
        } else if failed {
            "failed"
        } else if incomplete {
            "incomplete"
        } else {
            "reported_passed"
        };
        cases.insert(id.clone(), json!({"status": status, "steps": refs}));
    }
    let status = if !consistent {
        "inconsistent"
    } else if any_failed {
        "failed"
    } else if any_incomplete {
        "incomplete"
    } else {
        "reported_passed"
    };
    json!({"status": status, "cases": cases})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requires_the_cases_for_each_candidate() {
        for candidate in ["fips", "freenet", "rust-libp2p"] {
            let cases: serde_json::Map<String, Value> = required(candidate)
                .unwrap()
                .into_iter()
                .map(|id| (id.to_owned(), json!(["suite"])))
                .collect();
            let mut plan = json!({"schema": 2, "profile": {"candidate": candidate},
                "steps": [{"id": "suite"}], "case_steps": cases});
            assert!(validate(&plan).is_ok());
            plan["case_steps"]
                .as_object_mut()
                .unwrap()
                .remove("P292-COM-02");
            assert!(validate(&plan).is_err());
        }
        assert!(required("unknown").is_err());
    }
}
