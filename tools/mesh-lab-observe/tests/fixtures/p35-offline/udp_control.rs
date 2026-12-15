#![forbid(unsafe_code)]

use std::{io::ErrorKind, net::UdpSocket, time::Duration};

const RESOLVER: &str = "1.1.1.1:53";
const QUERY: &[u8] =
    b"\x50\x47\x01\x00\x00\x01\x00\x00\x00\x00\x00\x00\x07example\x03com\x00\x00\x01\x00\x01";

pub fn confirm_public_udp() {
    let socket = UdpSocket::bind("0.0.0.0:0").expect("abrir controle UDP");
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket
        .connect(RESOLVER)
        .expect("conectar controle UDP do host");
    assert_eq!(socket.send(QUERY).unwrap(), QUERY.len());
    let mut response = [0; 512];
    let size = socket
        .recv(&mut response)
        .expect("resposta do controle UDP do host");
    assert!(
        size >= 12
            && response[..2] == [0x50, 0x47]
            && response[2] & 0x80 != 0
            && response[3] & 0x0f == 0
            && u16::from_be_bytes([response[6], response[7]]) > 0,
        "resposta DNS pública inválida"
    );
}

pub fn assert_udp_unreachable() {
    let socket = UdpSocket::bind("0.0.0.0:0").expect("abrir sonda UDP");
    let error = socket
        .connect(RESOLVER)
        .and_then(|()| socket.send(QUERY).map(|_| ()))
        .expect_err("saída UDP pública disponível no contêiner");
    assert!(
        matches!(
            error.kind(),
            ErrorKind::NetworkUnreachable | ErrorKind::HostUnreachable
        ),
        "erro UDP inesperado: {error}"
    );
}
