#![forbid(unsafe_code)]

use std::{fs, io, net::TcpListener};

#[allow(dead_code)]
#[path = "p35-offline/udp_control.rs"]
mod udp_control;

fn main() -> io::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--udp-control") {
        udp_control::assert_udp_unreachable();
        return Ok(());
    }
    let status = fs::read_to_string("/proc/self/status")?;
    let field = |name: &str| {
        status
            .lines()
            .find_map(|line| line.strip_prefix(name))
            .map(str::trim)
            .ok_or_else(|| io::Error::other("campo de isolamento ausente"))
    };
    for name in ["CapEff:", "CapPrm:", "CapBnd:"] {
        if u64::from_str_radix(field(name)?, 16).map_err(io::Error::other)? != 0 {
            return Err(io::Error::other("capacidades presentes"));
        }
    }
    if field("NoNewPrivs:")? != "1" || field("Uid:")?.split_whitespace().next() != Some("65534") {
        return Err(io::Error::other("identidade ou privilégio inesperado"));
    }
    let mounts = fs::read_to_string("/proc/self/mountinfo")?;
    let root_readonly = mounts.lines().any(|line| {
        let fields: Vec<_> = line.split_whitespace().collect();
        fields.get(4) == Some(&"/")
            && fields
                .get(5)
                .is_some_and(|options| options.split(',').any(|option| option == "ro"))
    });
    if !root_readonly {
        return Err(io::Error::other("raiz gravável"));
    }
    let listener = TcpListener::bind("0.0.0.0:4000")?;
    for connection in listener.incoming() {
        drop(connection?);
    }
    Ok(())
}
