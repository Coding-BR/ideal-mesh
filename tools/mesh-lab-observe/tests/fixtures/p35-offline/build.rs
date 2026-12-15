#![forbid(unsafe_code)]

use std::{io::ErrorKind, net::TcpStream, path::Path, time::Duration};

fn main() {
    println!("cargo:rerun-if-env-changed=P35_CONTROL_ADDR");
    let address = std::env::var("P35_CONTROL_ADDR").expect("controle sintético ausente");
    let address = address.parse().expect("endereço numérico inválido");
    let error = TcpStream::connect_timeout(&address, Duration::from_secs(2))
        .expect_err("controle do host acessível no contêiner");
    assert!(matches!(
        error.kind(),
        ErrorKind::NetworkUnreachable | ErrorKind::HostUnreachable | ErrorKind::TimedOut
    ));
    assert!(std::fs::write(Path::new("/src/p35-write-probe"), b"probe").is_err());
}
