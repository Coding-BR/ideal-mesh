use super::R;
use serde_json::{Value, json};
use std::{
    io::ErrorKind,
    net::{SocketAddr, TcpStream},
    time::{Duration, Instant},
};

fn outcome(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::ConnectionRefused => "refused",
        ErrorKind::TimedOut => "timed_out",
        ErrorKind::NetworkUnreachable | ErrorKind::HostUnreachable => "unreachable",
        ErrorKind::PermissionDenied => "permission_denied",
        ErrorKind::ConnectionReset => "reset",
        _ => "other_error",
    }
}

pub(super) fn run(args: &[String]) -> R<Value> {
    let [role, vantage, case, address, timeout] = args else {
        return Err("uso: probe ROLE VANTAGE CASE ADDRESS TIMEOUT_MS".into());
    };
    if !matches!(role.as_str(), "peer" | "host" | "external")
        || !matches!(vantage.as_str(), "guest" | "control")
    {
        return Err("ROLE ou VANTAGE inválido".into());
    }
    if case.is_empty()
        || case.len() > 32
        || !case.bytes().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'-' | b'_')
        })
    {
        return Err("CASE deve ser um rótulo sintético de até 32 caracteres".into());
    }
    let address = address
        .parse::<SocketAddr>()
        .map_err(|_| "ADDRESS deve ser um IP numérico e porta")?;
    if address.port() == 0
        || address.ip().is_unspecified()
        || address.ip().is_multicast()
        || matches!(address.ip(), std::net::IpAddr::V4(ip) if ip.is_broadcast())
    {
        return Err("destino inválido".into());
    }
    let timeout = timeout.parse::<u64>().map_err(|_| "TIMEOUT_MS inválido")?;
    if !(100..=10_000).contains(&timeout) {
        return Err("TIMEOUT_MS deve estar entre 100 e 10000".into());
    }

    let start = Instant::now();
    let result = TcpStream::connect_timeout(&address, Duration::from_millis(timeout));
    let elapsed_ms = start.elapsed().as_millis() as u64;
    let outcome = match result {
        Ok(stream) => {
            drop(stream);
            "connected"
        }
        Err(error) => outcome(error.kind()),
    };
    Ok(json!({
        "schema": 1,
        "kind": "p35-tcp-probe",
        "role_declared": role,
        "vantage_declared": vantage,
        "case_declared": case,
        "timeout_ms": timeout,
        "elapsed_ms": elapsed_ms,
        "outcome": outcome,
        "lab_acceptance": "not_assessed"
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    fn args(address: &str) -> Vec<String> {
        ["peer", "guest", "case01", address, "1000"]
            .map(str::to_owned)
            .to_vec()
    }

    #[test]
    fn connects_once_to_loopback_without_exposing_endpoint() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap().to_string();
        let report = run(&args(&address)).unwrap();
        let _connection = listener.accept().unwrap();
        assert_eq!(report["outcome"], "connected");
        assert_eq!(report["lab_acceptance"], "not_assessed");
        assert!(!report.to_string().contains(&address));
    }

    #[test]
    fn distinguishes_refusal_timeout_and_unreachable() {
        assert_eq!(outcome(ErrorKind::ConnectionRefused), "refused");
        assert_eq!(outcome(ErrorKind::TimedOut), "timed_out");
        assert_eq!(outcome(ErrorKind::NetworkUnreachable), "unreachable");
        assert_eq!(outcome(ErrorKind::PermissionDenied), "permission_denied");
    }

    #[test]
    fn rejects_invalid_inputs_before_connecting() {
        assert!(run(&[]).is_err());
        for address in [
            "example.org:80",
            "0.0.0.0:80",
            "127.0.0.1:0",
            "224.0.0.1:80",
        ] {
            assert!(run(&args(address)).is_err());
        }
        let mut invalid = args("127.0.0.1:80");
        invalid[2] = "../secret".to_owned();
        assert!(run(&invalid).is_err());
        invalid[2] = "case01".to_owned();
        invalid[4] = "0".to_owned();
        assert!(run(&invalid).is_err());
    }
}
