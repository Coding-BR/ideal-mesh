#[path = "fixtures/p292_replay_vectors.rs"]
mod vectors;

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
