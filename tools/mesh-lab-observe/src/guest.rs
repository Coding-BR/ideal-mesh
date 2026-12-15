use super::{GUEST_SCHEMA, R};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    net::{IpAddr, Ipv4Addr, Ipv6Addr},
};

fn array(value: &Value) -> R<&Vec<Value>> {
    value
        .as_array()
        .ok_or_else(|| "resposta ip inválida".into())
}

fn text(value: &Value) -> R<&str> {
    value.as_str().ok_or_else(|| "campo ip inválido".into())
}

fn flags(value: &Value) -> R<BTreeSet<&str>> {
    array(value)?.iter().map(text).collect()
}

fn private_v4(ip: Ipv4Addr) -> bool {
    ip.is_private()
}

fn local_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    first & 0xfe00 == 0xfc00 || first & 0xffc0 == 0xfe80
}

fn local_prefix(ip: IpAddr, bits: u8) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let value = u32::from(ip);
            [
                (0x0a00_0000u32, 8),
                (0xac10_0000, 12),
                (0xc0a8_0000, 16),
                (0x7f00_0000, 8),
                (0xa9fe_0000, 16),
            ]
            .into_iter()
            .any(|(base, prefix)| bits >= prefix && value >> (32 - prefix) == base >> (32 - prefix))
        }
        IpAddr::V6(ip) => {
            let first = ip.segments()[0];
            (bits >= 7 && first & 0xfe00 == 0xfc00)
                || (bits >= 10 && first & 0xffc0 == 0xfe80)
                || (bits == 128 && ip.is_loopback())
        }
    }
}

fn prefix(value: &str, ipv6: bool) -> R<(IpAddr, u8)> {
    let (address, bits) = match value.split_once('/') {
        Some((address, bits)) => (address, bits.parse::<u8>()?),
        None => (value, if ipv6 { 128 } else { 32 }),
    };
    let ip = address.parse::<IpAddr>()?;
    if ip.is_ipv6() != ipv6 || bits > if ipv6 { 128 } else { 32 } {
        return Err("prefixo ip inválido".into());
    }
    Ok((ip, bits))
}

fn contains_prefix(address: IpAddr, address_bits: u8, route: IpAddr, route_bits: u8) -> bool {
    if route_bits < address_bits {
        return false;
    }
    match (address, route) {
        (IpAddr::V4(a), IpAddr::V4(b)) if address_bits <= 32 && route_bits <= 32 => {
            address_bits == 0
                || u32::from(a) >> (32 - address_bits) == u32::from(b) >> (32 - address_bits)
        }
        (IpAddr::V6(a), IpAddr::V6(b)) if address_bits <= 128 && route_bits <= 128 => {
            address_bits == 0
                || u128::from(a) >> (128 - address_bits) == u128::from(b) >> (128 - address_bits)
        }
        _ => false,
    }
}

fn local_special(ip: IpAddr, bits: u8, kind: &str) -> bool {
    match (ip, kind) {
        (IpAddr::V4(ip), "broadcast") => ip == Ipv4Addr::BROADCAST && bits == 32,
        (IpAddr::V4(ip), "multicast") => ip.is_multicast() && bits >= 4,
        (IpAddr::V6(ip), "multicast") => ip.is_multicast() && bits >= 8,
        _ => false,
    }
}

#[derive(Default)]
struct Counts {
    interfaces: usize,
    connected: usize,
    non_ethernet: usize,
    private_ipv4: usize,
    disallowed_addresses: usize,
    defaults: usize,
    next_hops: usize,
    nonlocal: usize,
    unexpected_interfaces: usize,
    unknown_routes: usize,
    direct_private_ipv4: usize,
    custom_rules: usize,
    missing_standard_rules: usize,
}

fn rules(value: &Value, counts: &mut Counts) -> R<()> {
    let mut seen = BTreeSet::new();
    for rule in array(value)? {
        let keys = rule.as_object().ok_or("regra ip inválida")?;
        let priority = rule["priority"].as_u64();
        let table = rule["table"]
            .as_str()
            .map(str::to_owned)
            .or_else(|| rule["table"].as_u64().map(|v| v.to_string()));
        let standard = match (priority, table.as_deref()) {
            (Some(0), Some("local" | "255")) => Some("local"),
            (Some(32766), Some("main" | "254")) => Some("main"),
            (Some(32767), Some("default" | "253")) => Some("default"),
            _ => None,
        };
        let plain = keys
            .keys()
            .all(|key| matches!(key.as_str(), "priority" | "src" | "table" | "protocol"))
            && rule["src"].as_str() == Some("all");
        if let Some(name) = standard.filter(|_| plain) {
            if !seen.insert(name) {
                counts.custom_rules += 1;
            }
        } else {
            counts.custom_rules += 1;
        }
    }
    counts.missing_standard_rules += ["local", "main"]
        .iter()
        .filter(|name| !seen.contains(**name))
        .count();
    Ok(())
}

fn routes(
    value: &Value,
    ipv6: bool,
    links: &BTreeMap<String, bool>,
    prefixes: &BTreeMap<String, Vec<(IpAddr, u8)>>,
    counts: &mut Counts,
) -> R<()> {
    for route in array(value)? {
        let kind = match route.get("type") {
            Some(value) => text(value)?,
            None => "unicast",
        };
        let has_next_hop = [
            "gateway",
            "via",
            "nhid",
            "multipath",
            "nexthops",
            "encap",
            "newdst",
        ]
        .iter()
        .any(|key| route.get(key).is_some());
        if has_next_hop {
            counts.next_hops += 1;
        }
        let dst = text(&route["dst"])?;
        let terminal = matches!(kind, "unreachable" | "prohibit" | "blackhole");
        let parsed = if dst == "default" {
            None
        } else {
            Some(prefix(dst, ipv6)?)
        };
        if terminal {
            continue;
        }
        if !matches!(
            kind,
            "unicast" | "local" | "broadcast" | "multicast" | "anycast"
        ) {
            counts.unknown_routes += 1;
        }
        let Some((ip, bits)) = parsed else {
            counts.defaults += 1;
            continue;
        };
        if bits == 0 {
            counts.defaults += 1;
            continue;
        }
        let dev = route["dev"].as_str();
        if !dev.is_some_and(|name| links.contains_key(name)) {
            counts.unexpected_interfaces += 1;
        }
        let on_interface = dev
            .and_then(|name| prefixes.get(name))
            .is_some_and(|addresses| {
                addresses.iter().any(|(address, address_bits)| {
                    contains_prefix(*address, *address_bits, ip, bits)
                })
            });
        let local = (local_prefix(ip, bits) && on_interface) || local_special(ip, bits, kind);
        if !local {
            counts.nonlocal += 1;
        }
        if !ipv6
            && matches!(ip, IpAddr::V4(address) if private_v4(address))
            && local_prefix(ip, bits)
            && kind == "unicast"
            && !has_next_hop
            && dev.is_some_and(|name| links.get(name) == Some(&false))
        {
            counts.direct_private_ipv4 += 1;
        }
    }
    Ok(())
}

fn evaluate(
    links: &Value,
    addresses: &Value,
    routes4: &Value,
    routes6: &Value,
    rules4: &Value,
    rules6: &Value,
) -> R<Value> {
    let mut counts = Counts::default();
    let mut names = BTreeMap::new();
    for link in array(links)? {
        let name = text(&link["ifname"])?;
        let flags = flags(&link["flags"])?;
        let loopback = flags.contains("LOOPBACK");
        if names.insert(name.to_owned(), loopback).is_some() {
            return Err("interface duplicada".into());
        }
        if !loopback {
            counts.interfaces += 1;
            if text(&link["link_type"])? != "ether" {
                counts.non_ethernet += 1;
            }
            if flags.contains("UP") && flags.contains("LOWER_UP") {
                counts.connected += 1;
            }
        }
    }
    if !names.values().any(|loopback| *loopback) {
        return Err("interface loopback ausente".into());
    }
    let mut seen = BTreeSet::new();
    let mut prefixes = BTreeMap::<String, Vec<(IpAddr, u8)>>::new();
    for address in array(addresses)? {
        let name = text(&address["ifname"])?;
        let loopback = *names.get(name).ok_or("interface mudou durante a coleta")?;
        if !seen.insert(name.to_owned()) {
            return Err("interface duplicada na coleta de endereços".into());
        }
        for info in array(&address["addr_info"])? {
            let family = text(&info["family"])?;
            let ip = text(&info["local"])?.parse::<IpAddr>()?;
            if !matches!(
                (family, ip),
                ("inet", IpAddr::V4(_)) | ("inet6", IpAddr::V6(_))
            ) {
                return Err("família de endereço inválida".into());
            }
            let bits = info["prefixlen"]
                .as_u64()
                .filter(|bits| *bits <= if ip.is_ipv6() { 128 } else { 32 })
                .ok_or("prefixo de endereço inválido")? as u8;
            if loopback {
                prefixes
                    .entry(name.to_owned())
                    .or_default()
                    .push((ip, bits));
                continue;
            }
            let invalid_state = info["tentative"] == true
                || info["dadfailed"] == true
                || info["flags"].as_array().is_some_and(|flags| {
                    flags
                        .iter()
                        .any(|flag| matches!(flag.as_str(), Some("tentative" | "dadfailed")))
                });
            match ip {
                IpAddr::V4(v4) if private_v4(v4) && local_prefix(ip, bits) && !invalid_state => {
                    counts.private_ipv4 += 1;
                    prefixes
                        .entry(name.to_owned())
                        .or_default()
                        .push((ip, bits));
                }
                IpAddr::V6(v6) if local_v6(v6) && local_prefix(ip, bits) && !invalid_state => {
                    prefixes
                        .entry(name.to_owned())
                        .or_default()
                        .push((ip, bits));
                }
                _ => counts.disallowed_addresses += 1,
            }
        }
    }
    if seen.len() != names.len() {
        return Err("coleta de endereços incompleta".into());
    }
    routes(routes4, false, &names, &prefixes, &mut counts)?;
    routes(routes6, true, &names, &prefixes, &mut counts)?;
    rules(rules4, &mut counts)?;
    rules(rules6, &mut counts)?;
    let passed = counts.interfaces == 1
        && counts.connected == 1
        && counts.non_ethernet == 0
        && counts.private_ipv4 > 0
        && counts.disallowed_addresses == 0
        && counts.defaults == 0
        && counts.next_hops == 0
        && counts.nonlocal == 0
        && counts.unexpected_interfaces == 0
        && counts.unknown_routes == 0
        && counts.direct_private_ipv4 > 0
        && counts.custom_rules == 0
        && counts.missing_standard_rules == 0;
    Ok(json!({
        "schema": GUEST_SCHEMA,
        "kind": "p35-guest-network-observation",
        "guest_configuration_checks_passed": passed,
        "lab_acceptance": "not_assessed",
        "counts": {
            "non_loopback_interfaces": counts.interfaces, "connected_interfaces": counts.connected,
            "non_ethernet_interfaces": counts.non_ethernet,
            "private_ipv4_addresses": counts.private_ipv4, "disallowed_addresses": counts.disallowed_addresses,
            "default_routes": counts.defaults, "next_hop_routes": counts.next_hops,
            "nonlocal_routes": counts.nonlocal, "unexpected_route_interfaces": counts.unexpected_interfaces,
            "unknown_route_types": counts.unknown_routes, "direct_private_ipv4_routes": counts.direct_private_ipv4,
            "custom_rules": counts.custom_rules, "missing_standard_rules": counts.missing_standard_rules
        }
    }))
}

#[cfg(target_os = "linux")]
fn ip(args: &[&str]) -> R<Value> {
    let output = std::process::Command::new("ip").args(args).output()?;
    if !output.status.success() {
        return Err("iproute2 falhou durante a coleta".into());
    }
    Ok(serde_json::from_slice(&output.stdout)?)
}

#[cfg(target_os = "linux")]
pub(super) fn observe() -> R<Value> {
    evaluate(
        &ip(&["-j", "link", "show"])?,
        &ip(&["-j", "address", "show"])?,
        &ip(&["-j", "-4", "route", "show", "table", "all"])?,
        &ip(&["-j", "-6", "route", "show", "table", "all"])?,
        &ip(&["-j", "-4", "rule", "show"])?,
        &ip(&["-j", "-6", "rule", "show"])?,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> [Value; 6] {
        let rules = json!([
            {"priority": 0, "src": "all", "table": "local"},
            {"priority": 32766, "src": "all", "table": "main"}
        ]);
        [
            json!([
                {"ifname": "lo", "flags": ["LOOPBACK", "UP", "LOWER_UP"]},
                {"ifname": "eth0", "link_type": "ether", "flags": ["BROADCAST", "UP", "LOWER_UP"]}
            ]),
            json!([
                {"ifname": "lo", "addr_info": [{"family": "inet", "local": "127.0.0.1", "prefixlen": 8}]},
                {"ifname": "eth0", "addr_info": [
                    {"family": "inet", "local": "10.77.0.2", "prefixlen": 24},
                    {"family": "inet6", "local": "fe80::2", "prefixlen": 64}
                ]}
            ]),
            json!([{"dst": "10.77.0.0/24", "dev": "eth0"},
                {"type": "local", "dst": "127.0.0.1", "dev": "lo"}]),
            json!([{"dst": "fe80::/64", "dev": "eth0"},
                {"type": "multicast", "dst": "ff00::/8", "dev": "eth0"},
                {"type": "unreachable", "dst": "default"}]),
            rules.clone(),
            rules,
        ]
    }

    fn assess(input: &[Value; 6]) -> R<Value> {
        evaluate(
            &input[0], &input[1], &input[2], &input[3], &input[4], &input[5],
        )
    }

    #[test]
    fn accepts_private_guest_and_redacts_identifiers() {
        let result = assess(&fixture()).unwrap();
        assert_eq!(result["schema"], 2);
        assert_eq!(result["guest_configuration_checks_passed"], true);
        assert_eq!(result["lab_acceptance"], "not_assessed");
        let output = result.to_string();
        for secret in ["10.77.0.2", "fe80::2", "eth0"] {
            assert!(!output.contains(secret));
        }
    }

    #[test]
    fn rejects_default_gateway_and_nonlocal_routes() {
        for route in [
            json!({"dst": "default", "gateway": "10.77.0.1", "dev": "eth0"}),
            json!({"dst": "8.8.8.8/32", "dev": "eth0"}),
            json!({"dst": "10.0.0.0/1", "dev": "eth0"}),
            json!({"dst": "10.77.0.0/24", "dev": "eth0", "nhid": 1}),
            json!({"type": "throw", "dst": "10.77.0.0/24", "dev": "eth0"}),
        ] {
            let mut input = fixture();
            input[2].as_array_mut().unwrap().push(route);
            assert_eq!(
                assess(&input).unwrap()["guest_configuration_checks_passed"],
                false
            );
        }
    }

    #[test]
    fn requires_routes_within_the_interface_subnet() {
        for (family, destination) in [
            (2, "10.77.1.0/24"),
            (2, "10.0.0.0/8"),
            (3, "fe80:1::/64"),
            (3, "fe80::/10"),
        ] {
            let mut input = fixture();
            input[family]
                .as_array_mut()
                .unwrap()
                .push(json!({"dst": destination, "dev": "eth0"}));
            let result = assess(&input).unwrap();
            assert_eq!(
                result["guest_configuration_checks_passed"], false,
                "{destination}"
            );
            assert_eq!(result["counts"]["nonlocal_routes"], 1, "{destination}");
        }
        let mut input = fixture();
        input[2]
            .as_array_mut()
            .unwrap()
            .push(json!({"dst": "10.77.0.128/25", "dev": "eth0"}));
        assert_eq!(
            assess(&input).unwrap()["guest_configuration_checks_passed"],
            true
        );
    }

    #[test]
    fn rejects_invalid_address_prefixes() {
        for prefix in [json!(33), json!(-1), json!(null), json!("24")] {
            let mut input = fixture();
            input[1][1]["addr_info"][0]["prefixlen"] = prefix;
            assert!(assess(&input).is_err());
        }
        let mut input = fixture();
        input[1][1]["addr_info"][0]["prefixlen"] = json!(7);
        assert_eq!(
            assess(&input).unwrap()["guest_configuration_checks_passed"],
            false
        );
    }

    #[test]
    fn rejects_extra_interfaces_public_addresses_and_policy_rules() {
        let mut extra = fixture();
        extra[0]
            .as_array_mut()
            .unwrap()
            .push(json!({"ifname": "eth1", "link_type": "ether", "flags": []}));
        extra[1]
            .as_array_mut()
            .unwrap()
            .push(json!({"ifname": "eth1", "addr_info": []}));
        assert_eq!(
            assess(&extra).unwrap()["guest_configuration_checks_passed"],
            false
        );
        let mut public = fixture();
        public[1][1]["addr_info"]
            .as_array_mut()
            .unwrap()
            .push(json!({"family": "inet6", "local": "2001:db8::1", "prefixlen": 64}));
        assert_eq!(
            assess(&public).unwrap()["guest_configuration_checks_passed"],
            false
        );
        let mut policy = fixture();
        policy[4]
            .as_array_mut()
            .unwrap()
            .push(json!({"priority": 100, "src": "all", "table": 100}));
        assert_eq!(
            assess(&policy).unwrap()["guest_configuration_checks_passed"],
            false
        );
    }

    #[test]
    fn rejects_tunnels_tentative_addresses_and_ipv6_defaults() {
        let mut tunnel = fixture();
        tunnel[0][1]["link_type"] = json!("none");
        assert_eq!(
            assess(&tunnel).unwrap()["guest_configuration_checks_passed"],
            false
        );
        let mut tentative = fixture();
        tentative[1][1]["addr_info"][0]["tentative"] = json!(true);
        assert_eq!(
            assess(&tentative).unwrap()["guest_configuration_checks_passed"],
            false
        );
        let mut ipv6 = fixture();
        ipv6[3]
            .as_array_mut()
            .unwrap()
            .push(json!({"dst": "default", "dev": "eth0"}));
        assert_eq!(
            assess(&ipv6).unwrap()["guest_configuration_checks_passed"],
            false
        );
    }

    #[test]
    fn rejects_incomplete_or_malformed_observations() {
        let mut input = fixture();
        input[1].as_array_mut().unwrap().pop();
        assert!(assess(&input).is_err());
        let mut input = fixture();
        input[2][0]["dst"] = json!("invalid");
        assert!(assess(&input).is_err());
        let mut input = fixture();
        input[4] = json!([]);
        assert_eq!(
            assess(&input).unwrap()["guest_configuration_checks_passed"],
            false
        );
    }
}
