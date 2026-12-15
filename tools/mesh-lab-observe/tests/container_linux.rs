#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use serde_json::Value;

#[allow(dead_code)]
#[path = "fixtures/p35-offline/udp_control.rs"]
mod udp_control;
use std::{
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    process::{Command, Output},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn output(program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .output()
        .expect("iniciar comando do laboratório sintético")
}

fn checked(program: &str, args: &[&str]) -> Vec<u8> {
    let result = output(program, args);
    assert!(
        result.status.success(),
        "{program} falhou no laboratório sintético"
    );
    result.stdout
}

fn sudo(args: &[&str]) -> Vec<u8> {
    let mut full = vec!["-n"];
    full.extend_from_slice(args);
    checked("sudo", &full)
}

fn namespace(pid: &str, args: &[&str]) -> Vec<u8> {
    let mut full = vec!["nsenter", "-t", pid, "-n", "--", "ip"];
    full.extend_from_slice(args);
    sudo(&full)
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap().trim().to_owned()
}

struct Lab {
    dir: PathBuf,
    tag: String,
    containers: Vec<String>,
    host_links: Vec<String>,
}

impl Lab {
    fn close(&mut self) {
        while let Some(id) = self.containers.last() {
            checked("docker", &["rm", "-f", id]);
            self.containers.pop();
        }
        while let Some(link) = self.host_links.last() {
            let result = output("sudo", &["-n", "ip", "link", "show", "dev", link]);
            if result.status.success() {
                sudo(&["ip", "link", "del", "dev", link]);
            }
            self.host_links.pop();
        }
        checked("docker", &["image", "rm", &self.tag]);
        fs::remove_dir_all(&self.dir).unwrap();
        self.tag.clear();
    }

    fn create_peer(&mut self) -> String {
        let id = text(checked(
            "docker",
            &[
                "create",
                "--network",
                "none",
                "--ipc",
                "none",
                "--read-only",
                "--cap-drop",
                "ALL",
                "--security-opt",
                "no-new-privileges=true",
                "--user",
                "65534:65534",
                "--pids-limit",
                "64",
                "--memory",
                "128m",
                "--cpus",
                "1",
                &self.tag,
                "/peer",
            ],
        ));
        assert!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()));
        self.containers.push(id.clone());
        checked("docker", &["start", &id]);
        let inspect: Value = serde_json::from_slice(&checked("docker", &["inspect", &id])).unwrap();
        let c = &inspect[0];
        assert_eq!(c["HostConfig"]["NetworkMode"], "none");
        assert_eq!(c["HostConfig"]["ReadonlyRootfs"], true);
        assert_eq!(c["HostConfig"]["Privileged"], false);
        assert_eq!(c["Config"]["User"], "65534:65534");
        assert!(
            c["HostConfig"]["CapDrop"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == "ALL")
        );
        assert!(
            c["HostConfig"]["SecurityOpt"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v
                    .as_str()
                    .is_some_and(|s| s.starts_with("no-new-privileges")))
        );
        assert_eq!(c["Mounts"].as_array().unwrap().len(), 0);
        assert!(
            c["HostConfig"]["Binds"].is_null()
                || c["HostConfig"]["Binds"]
                    .as_array()
                    .is_some_and(|v| v.is_empty())
        );
        let pid = c["State"]["Pid"].as_u64().unwrap();
        assert!(pid > 1);
        pid.to_string()
    }

    fn probe(&self, id: &str, role: &str, address: SocketAddr) -> String {
        let bytes = checked(
            "docker",
            &[
                "exec",
                id,
                "/observer",
                "probe",
                role,
                "guest",
                "synthetic",
                &address.to_string(),
                "1000",
            ],
        );
        let value: Value = serde_json::from_slice(&bytes).unwrap();
        value["outcome"].as_str().unwrap().to_owned()
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        for id in &self.containers {
            let _ = output("docker", &["rm", "-f", id]);
        }
        for link in &self.host_links {
            let _ = output("sudo", &["-n", "ip", "link", "del", "dev", link]);
        }
        if !self.tag.is_empty() {
            let _ = output("docker", &["image", "rm", &self.tag]);
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
}

fn host_private_address() -> Ipv4Addr {
    let addresses: Value = serde_json::from_slice(&sudo(&[
        "ip", "-j", "-4", "addr", "show", "scope", "global",
    ]))
    .unwrap();
    addresses
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|link| link["addr_info"].as_array())
        .flatten()
        .filter_map(|entry| entry["local"].as_str()?.parse::<Ipv4Addr>().ok())
        .find(|address| address.is_private())
        .expect("runner precisa de IPv4 privado para o controle do host")
}

fn control_listener(ip: Ipv4Addr) -> (TcpListener, SocketAddr) {
    let listener = TcpListener::bind((ip, 0)).unwrap();
    let address = listener.local_addr().unwrap();
    let stream = TcpStream::connect_timeout(&address, Duration::from_secs(2)).unwrap();
    drop(stream);
    (listener, address)
}

fn public_control() -> SocketAddr {
    let addresses = ("github.com", 443)
        .to_socket_addrs()
        .expect("resolver controle público");
    addresses
        .filter(|address| match address.ip() {
            IpAddr::V4(ip) => {
                let [a, b, c, _] = ip.octets();
                !ip.is_private()
                    && !ip.is_loopback()
                    && !ip.is_link_local()
                    && !ip.is_broadcast()
                    && !ip.is_unspecified()
                    && !ip.is_multicast()
                    && a != 0
                    && a < 240
                    && !(a == 100 && (64..=127).contains(&b))
                    && !(a == 192 && b == 0 && (c == 0 || c == 2))
                    && !(a == 198 && (b == 18 || b == 19 || (b == 51 && c == 100)))
                    && !(a == 203 && b == 0 && c == 113)
            }
            IpAddr::V6(_) => false,
        })
        .take(8)
        .find(|address| TcpStream::connect_timeout(address, Duration::from_secs(3)).is_ok())
        .expect("controle público IPv4 precisa ser acessível no runner")
}

fn confirm_public_control(address: SocketAddr) {
    assert!(
        TcpStream::connect_timeout(&address, Duration::from_secs(3)).is_ok(),
        "controle público deixou de responder ao runner"
    );
}

fn assert_no_default(pid: &str) {
    for family in ["-4", "-6"] {
        let routes: Value =
            serde_json::from_slice(&namespace(pid, &["-j", family, "route", "show", "default"]))
                .unwrap();
        assert!(
            routes.as_array().unwrap().is_empty(),
            "rota padrão inesperada"
        );
    }
}

#[test]
#[ignore = "requer runner Linux hospedado dedicado e habilitação explícita"]
fn synthetic_container_isolation() {
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(
        std::env::var("RUNNER_ENVIRONMENT").as_deref(),
        Ok("github-hosted")
    );
    assert_eq!(
        std::env::var("MESH_P35_CONTAINER_SYNTHETIC").as_deref(),
        Ok("1")
    );
    assert_ne!(text(checked("id", &["-u"])), "0");
    assert!(std::env::var_os("DOCKER_HOST").is_none());
    assert_eq!(text(checked("docker", &["context", "show"])), "default");
    let observer = Path::new(&std::env::var("MESH_P35_STATIC_OBSERVER").unwrap()).to_path_buf();
    let peer = Path::new(&std::env::var("MESH_P35_STATIC_PEER").unwrap()).to_path_buf();
    assert!(observer.is_file() && peer.is_file());
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();
    let name = format!("{nonce:08x}");
    let dir = std::env::temp_dir().join(format!("mesh-container-{name}"));
    fs::create_dir(&dir).unwrap();
    let mut lab = Lab {
        dir,
        tag: format!("ideal-mesh-p35-synthetic-{name}"),
        containers: Vec::new(),
        host_links: Vec::new(),
    };
    fs::copy(observer, lab.dir.join("observer")).unwrap();
    fs::copy(peer, lab.dir.join("peer")).unwrap();
    fs::write(
        lab.dir.join("Dockerfile"),
        "FROM scratch\nCOPY observer /observer\nCOPY peer /peer\n",
    )
    .unwrap();
    checked(
        "docker",
        &[
            "build",
            "--network",
            "none",
            "--tag",
            &lab.tag,
            lab.dir.to_str().unwrap(),
        ],
    );
    let a = lab.create_peer();
    let b = lab.create_peer();
    let left = format!("im{name}a");
    let right = format!("im{name}b");
    sudo(&[
        "ip", "link", "add", &left, "type", "veth", "peer", "name", &right,
    ]);
    lab.host_links.extend([left.clone(), right.clone()]);
    sudo(&["ip", "link", "set", "dev", &left, "netns", &a]);
    sudo(&["ip", "link", "set", "dev", &right, "netns", &b]);
    for (pid, link, address) in [(&a, &left, "10.77.0.1/24"), (&b, &right, "10.77.0.2/24")] {
        namespace(pid, &["link", "set", "dev", link, "name", "eth0"]);
        namespace(pid, &["link", "set", "dev", "eth0", "addrgenmode", "none"]);
        namespace(pid, &["addr", "add", address, "dev", "eth0"]);
        namespace(pid, &["link", "set", "dev", "eth0", "up"]);
        assert_no_default(pid);
    }
    let host_ip = host_private_address();
    assert_ne!(host_ip, Ipv4Addr::new(10, 77, 0, 1));
    assert_ne!(host_ip, Ipv4Addr::new(10, 77, 0, 2));
    let dummy = format!("im{name}d");
    sudo(&["ip", "link", "add", &dummy, "type", "dummy"]);
    lab.host_links.push(dummy.clone());
    sudo(&["ip", "addr", "add", "198.51.100.1/32", "dev", &dummy]);
    sudo(&["ip", "link", "set", "dev", &dummy, "up"]);
    let (_host, host) = control_listener(host_ip);
    let (_external, external) = control_listener(Ipv4Addr::new(198, 51, 100, 1));
    let public = public_control();
    udp_control::confirm_public_udp();
    let ids = lab.containers.clone();
    for (id, peer_ip) in [(&ids[0], "10.77.0.2"), (&ids[1], "10.77.0.1")] {
        let peer = SocketAddr::new(IpAddr::V4(peer_ip.parse().unwrap()), 4000);
        let deadline = Instant::now() + Duration::from_secs(10);
        while lab.probe(id, "peer", peer) != "connected" {
            assert!(Instant::now() < deadline, "peer sintético não iniciou");
            thread::sleep(Duration::from_millis(100));
        }
        for (role, address) in [("host", host), ("external", external), ("external", public)] {
            let outcome = lab.probe(id, role, address);
            assert!(
                matches!(outcome.as_str(), "unreachable" | "timed_out"),
                "acesso inesperado ao controle sintético"
            );
        }
        checked("docker", &["exec", id, "/peer", "--udp-control"]);
    }
    confirm_public_control(public);
    udp_control::confirm_public_udp();
    lab.close();
    println!("P35_SYNTHETIC_CONTAINER_CHECKS_PASSED");
}

#[test]
#[ignore = "requer runner Linux hospedado dedicado e habilitação explícita"]
fn synthetic_offline_build() {
    assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
    assert_eq!(
        std::env::var("RUNNER_ENVIRONMENT").as_deref(),
        Ok("github-hosted")
    );
    assert_eq!(
        std::env::var("MESH_P35_OFFLINE_SYNTHETIC").as_deref(),
        Ok("1")
    );
    assert_ne!(text(checked("id", &["-u"])), "0");
    assert!(std::env::var_os("DOCKER_HOST").is_none());
    assert_eq!(text(checked("docker", &["context", "show"])), "default");
    let bootstrap = PathBuf::from(std::env::var_os("MESH_P35_OFFLINE_BOOTSTRAP").unwrap());
    assert!(bootstrap.is_file());
    let cargo_home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap()).join(".cargo"));
    let nonce = format!(
        "{:x}-{:x}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let dir = std::env::temp_dir().join(format!("mesh-offline-{nonce}"));
    fs::create_dir(&dir).unwrap();
    let mut lab = Lab {
        dir,
        tag: format!("ideal-mesh-p35-offline-{nonce}"),
        containers: Vec::new(),
        host_links: Vec::new(),
    };
    let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/p35-offline");
    for relative in [
        "Cargo.toml",
        "Cargo.lock",
        "build.rs",
        "udp_control.rs",
        "src/lib.rs",
    ] {
        let destination = lab.dir.join("src").join(relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(fixture.join(relative), destination).unwrap();
    }
    fs::copy(&bootstrap, lab.dir.join("bootstrap")).unwrap();
    let seed = lab.dir.join("seed");
    fs::create_dir_all(&seed).unwrap();
    fs::copy(fixture.join("Cargo.lock"), seed.join("Cargo.lock")).unwrap();
    let index = "registry/index/index.crates.io-1949cf8c6b5b557f";
    let archive = "registry/cache/index.crates.io-1949cf8c6b5b557f/itoa-1.0.19.crate";
    for relative in [
        format!("{index}/config.json"),
        format!("{index}/.cache/it/oa/itoa"),
        archive.to_owned(),
    ] {
        let destination = seed.join("cargo-home").join(&relative);
        fs::create_dir_all(destination.parent().unwrap()).unwrap();
        fs::copy(cargo_home.join(relative), destination).unwrap();
    }
    let lock = fixture.join("Cargo.lock");
    for mode in ["cargo-verify", "index-verify"] {
        checked(
            env!("CARGO_BIN_EXE_mesh-lab-observe"),
            &[
                "bundle",
                mode,
                seed.to_str().unwrap(),
                lock.to_str().unwrap(),
            ],
        );
    }
    let image = "rust:1.100.1-slim-bookworm@sha256:7f55bdacb9854ccd96333fc949abd7a6d8b8eff9e0e50463b4980dd2b30eba57";
    checked("docker", &["pull", "--platform", "linux/amd64", image]);
    let inspect: Value =
        serde_json::from_slice(&checked("docker", &["image", "inspect", image])).unwrap();
    assert_eq!(inspect[0]["Architecture"], "amd64");
    assert_eq!(inspect[0]["Os"], "linux");
    assert!(
        inspect[0]["RepoDigests"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d.as_str().is_some_and(|s| s.ends_with(
                "@sha256:7f55bdacb9854ccd96333fc949abd7a6d8b8eff9e0e50463b4980dd2b30eba57"
            )))
    );
    fs::write(
        lab.dir.join("Dockerfile"),
        format!("FROM {image}\nCOPY src /src\nCOPY seed /seed\nCOPY bootstrap /bootstrap\n"),
    )
    .unwrap();
    checked(
        "docker",
        &[
            "build",
            "--network",
            "none",
            "--tag",
            &lab.tag,
            lab.dir.to_str().unwrap(),
        ],
    );
    let (_listener, address) = control_listener(host_private_address());
    let public = public_control();
    udp_control::confirm_public_udp();
    let id = text(checked(
        "docker",
        &[
            "create",
            "--network",
            "none",
            "--ipc",
            "none",
            "--read-only",
            "--cap-drop",
            "ALL",
            "--security-opt",
            "no-new-privileges=true",
            "--user",
            "65534:65534",
            "--pids-limit",
            "64",
            "--memory",
            "512m",
            "--cpus",
            "2",
            "--tmpfs",
            "/work:rw,exec,nosuid,nodev,size=256m,uid=65534,gid=65534,mode=0700",
            "--tmpfs",
            "/tmp:rw,nosuid,nodev,size=64m,mode=1777",
            "--env",
            &format!("P35_CONTROL_ADDR={address}"),
            "--env",
            &format!("P35_PUBLIC_CONTROL_ADDR={public}"),
            "--entrypoint",
            "/bootstrap",
            &lab.tag,
        ],
    ));
    assert!(id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit()));
    lab.containers.push(id.clone());
    let inspect: Value = serde_json::from_slice(&checked("docker", &["inspect", &id])).unwrap();
    let c = &inspect[0];
    assert_eq!(c["HostConfig"]["NetworkMode"], "none");
    assert_eq!(c["HostConfig"]["ReadonlyRootfs"], true);
    assert_eq!(c["HostConfig"]["Privileged"], false);
    assert_eq!(c["Config"]["User"], "65534:65534");
    assert!(
        c["HostConfig"]["CapDrop"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v == "ALL")
    );
    assert!(
        c["HostConfig"]["SecurityOpt"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v
                .as_str()
                .is_some_and(|s| s.starts_with("no-new-privileges")))
    );
    assert!(
        c["Mounts"]
            .as_array()
            .unwrap()
            .iter()
            .all(|m| m["Type"] == "tmpfs")
    );
    assert!(c["HostConfig"]["Binds"].is_null());
    let result = output("docker", &["start", "-a", &id]);
    assert!(
        result.status.success(),
        "compilação sintética: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("P35_OFFLINE_SYNTHETIC_BUILD_PASSED"));
    confirm_public_control(public);
    udp_control::confirm_public_udp();
    lab.close();
    println!("P35_OFFLINE_SYNTHETIC_BUILD_PASSED");
}
