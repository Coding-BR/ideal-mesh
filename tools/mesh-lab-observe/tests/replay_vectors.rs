#[path = "fixtures/p292_replay_vectors.rs"]
mod vectors;
#[path = "fixtures/p292_replay_vectors_v2.rs"]
mod vectors_v2;

#[path = "fixtures/replay_bitmap_model.rs"]
mod bitmap;
#[path = "fixtures/replay_conformance.rs"]
mod conformance;

#[test]
fn generated_vectors_match_the_pinned_fixture() {
    let expected = include_str!("fixtures/p292-fips-replay-v1.json").replace("\r\n", "\n");
    assert_eq!(vectors::render(), expected);
}

#[test]
fn fixture_is_valid_json_with_lossless_counters() {
    let fixture: serde_json::Value = serde_json::from_str(&vectors::render()).unwrap();
    assert_eq!(fixture["schema"], 1);
    assert_eq!(fixture["window"], 2048);
    let mut ids = std::collections::BTreeSet::new();
    for case in fixture["cases"].as_array().unwrap() {
        assert!(ids.insert(case["id"].as_str().unwrap()));
        for step in case["steps"].as_array().unwrap() {
            let counter = step["counter"].as_str().unwrap();
            assert_eq!(counter.parse::<u64>().unwrap().to_string(), counter);
            match step["op"].as_str().unwrap() {
                "check" => assert!(step["expected"].is_boolean()),
                "accept" => assert!(step.get("expected").is_none()),
                op => panic!("operação desconhecida: {op}"),
            }
        }
    }
    assert_eq!(ids.len(), 5);
    assert!(ids.contains("u64-boundary"));
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/p292-fips-replay-v1.json")).unwrap()
}

#[test]
fn independent_bitmap_matches_all_vectors() {
    let mismatches =
        conformance::run(&fixture(), || bitmap::Bitmap::new(bitmap::Fault::None)).unwrap();
    assert!(mismatches.is_empty(), "{mismatches:?}");
}

#[test]
fn detects_each_narrowing_fault_in_its_own_case() {
    for (fault, expected_case) in [
        (bitmap::Fault::Check, "check-large-distance"),
        (bitmap::Fault::Advance, "advance-large-distance"),
        (bitmap::Fault::OldAccept, "direct-stale-accept"),
    ] {
        let mismatches = conformance::run(&fixture(), || bitmap::Bitmap::new(fault)).unwrap();
        assert!(
            mismatches.iter().any(|m| m.case == expected_case),
            "{expected_case}: {mismatches:?}"
        );
    }
}

#[test]
fn rejects_invalid_vectors_before_creating_adapters() {
    let original = fixture();
    let mut bad_counter = original.clone();
    bad_counter["cases"][0]["steps"][0]["counter"] = serde_json::json!("18446744073709551616");
    let mut duplicate = original.clone();
    duplicate["cases"][1]["id"] = duplicate["cases"][0]["id"].clone();
    let mut bad_op = original;
    bad_op["cases"][0]["steps"][0]["op"] = serde_json::json!("unknown");
    let mut no_checks = fixture();
    no_checks["cases"][0]["steps"] = serde_json::json!([{"op": "accept", "counter": "0"}]);
    for invalid in [bad_counter, duplicate, bad_op, no_checks] {
        let mut created = false;
        assert!(
            conformance::run(&invalid, || {
                created = true;
                bitmap::Bitmap::new(bitmap::Fault::None)
            })
            .is_err()
        );
        assert!(!created);
    }
}

struct CheckedBitmap(bitmap::Bitmap);

impl conformance::ReplayState for CheckedBitmap {
    fn check(&self, counter: u64) -> bool {
        counter != u64::MAX && self.0.check(counter)
    }

    fn accept(&mut self, counter: u64) {
        assert!(self.check(counter));
        self.0.accept(counter);
    }
}

fn checked_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("fixtures/p292-fips-replay-v2.json")).unwrap()
}

#[test]
fn checked_vectors_match_pin_contract_and_detect_narrowing() {
    let expected = include_str!("fixtures/p292-fips-replay-v2.json").replace("\r\n", "\n");
    assert_eq!(vectors_v2::render(), expected);
    let fixture = checked_fixture();
    let run =
        |fault| conformance::run(&fixture, || CheckedBitmap(bitmap::Bitmap::new(fault))).unwrap();
    assert!(run(bitmap::Fault::None).is_empty());
    for (fault, case) in [
        (bitmap::Fault::Check, "check-large-distance"),
        (bitmap::Fault::Advance, "advance-large-distance"),
    ] {
        let mismatches = run(fault);
        assert!(mismatches.iter().any(|m| m.case == case), "{mismatches:?}");
    }
}

#[test]
fn checked_vectors_refuse_unsafe_accepts_before_creating_adapter() {
    for steps in [
        serde_json::json!([{"op":"accept","counter":"0"}, {"op":"check","counter":"0","expected":false}]),
        serde_json::json!([{"op":"check","counter":"0","expected":false}, {"op":"accept","counter":"0"}]),
        serde_json::json!([{"op":"check","counter":"18446744073709551615","expected":true}]),
    ] {
        let mut fixture = checked_fixture();
        fixture["cases"][0]["steps"] = steps;
        let mut created = false;
        assert!(
            conformance::run(&fixture, || {
                created = true;
                CheckedBitmap(bitmap::Bitmap::new(bitmap::Fault::None))
            })
            .is_err()
        );
        assert!(!created);
    }
}

#[test]
fn checked_runner_skips_accept_when_adapter_rejects() {
    struct Reject;
    impl conformance::ReplayState for Reject {
        fn check(&self, _: u64) -> bool {
            false
        }
        fn accept(&mut self, _: u64) {
            panic!("accept sem check positivo")
        }
    }
    let mismatches = conformance::run(&checked_fixture(), || Reject).unwrap();
    assert!(mismatches.iter().any(|m| m.expected && !m.observed));
}

#[test]
#[ignore = "requer execução explícita em ARM32"]
fn arm32_runtime() {
    assert_eq!(std::env::consts::ARCH, "arm");
    assert_eq!(usize::BITS, 32);
    println!(
        "P474_RUNTIME arch={} usize_bits={}",
        std::env::consts::ARCH,
        usize::BITS
    );
}
