#![forbid(unsafe_code)]

use serde_json::Value;
use std::{
    fs,
    io::{BufRead, BufReader, ErrorKind, Write},
    net::TcpListener,
    path::{Path, PathBuf},
    process::{Child, Command, Output, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

fn ip(args: &[&str]) {
    let output = Command::new("sudo")
        .args(["-n", "ip"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "ip {:?}: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
}

fn id(flag: &str) -> String {
    let output = Command::new("id").arg(flag).output().unwrap();
    assert!(output.status.success());
    let value = String::from_utf8(output.stdout).unwrap().trim().to_owned();
    assert!(!value.is_empty() && value.bytes().all(|b| b.is_ascii_digit()));
    value
}

struct Lab {
    names: Vec<String>,
    uid: String,
    gid: String,
}

impl Lab {
    fn new() -> Self {
        assert!(cfg!(target_os = "linux"), "o teste requer Linux");
        assert_eq!(std::env::var("GITHUB_ACTIONS").as_deref(), Ok("true"));
        assert_eq!(
            std::env::var("RUNNER_ENVIRONMENT").as_deref(),
            Ok("github-hosted")
        );
        assert_eq!(std::env::var("MESH_P35_SYNTHETIC").as_deref(), Ok("1"));
        let uid = id("-u");
        assert_ne!(uid, "0", "execute o teste como usuário sem privilégios");
        let mut lab = Self {
            names: Vec::new(),
            uid,
            gid: id("-g"),
        };
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        for suffix in ["a", "b", "c", "d"] {
            let name = format!("im-p35-{}-{nonce}-{suffix}", std::process::id());
            ip(&["netns", "add", &name]);
            lab.names.push(name);
        }
        for (left, right, left_ip, right_ip) in [
            (0, 1, "10.77.0.1/24", "10.77.0.2/24"),
            (2, 3, "10.88.0.1/24", "10.88.0.2/24"),
        ] {
            let a = &lab.names[left];
            let b = &lab.names[right];
            ip(&[
                "-n", a, "link", "add", "va", "type", "veth", "peer", "name", "vb", "netns", b,
            ]);
            ip(&["-n", a, "link", "set", "va", "name", "eth0"]);
            ip(&["-n", b, "link", "set", "vb", "name", "eth0"]);
            for (ns, address) in [(a, left_ip), (b, right_ip)] {
                ip(&["-n", ns, "link", "set", "lo", "up"]);
                ip(&[
                    "-n",
                    ns,
                    "link",
                    "set",
                    "dev",
                    "eth0",
                    "addrgenmode",
                    "none",
                ]);
                ip(&["-n", ns, "addr", "add", address, "dev", "eth0"]);
                ip(&["-n", ns, "link", "set", "dev", "eth0", "up"]);
            }
        }
        lab
    }

    fn command(&self, ns: usize, executable: &Path, args: &[&str]) -> Command {
        let mut command = Command::new("sudo");
        command
            .args(["-n", "ip", "netns", "exec", &self.names[ns], "setpriv"])
            .arg(format!("--reuid={}", self.uid))
            .arg(format!("--regid={}", self.gid))
            .args(["--clear-groups"])
            .arg(executable)
            .args(args);
        command
    }

    fn tool(&self, ns: usize, args: &[&str], expected: i32) -> Vec<u8> {
        let output = self
            .command(ns, Path::new(env!("CARGO_BIN_EXE_mesh-lab-observe")), args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        output.stdout
    }

    fn close(&mut self) {
        while let Some(name) = self.names.last() {
            ip(&["netns", "del", name]);
            self.names.pop();
        }
    }
}

impl Drop for Lab {
    fn drop(&mut self) {
        for name in self.names.iter().rev() {
            let _ = Command::new("sudo")
                .args(["-n", "ip", "netns", "del", name])
                .output();
        }
    }
}

struct Server(Option<Child>);

impl Server {
    fn start(lab: &Lab, ns: usize, address: &str) -> Self {
        let setting = format!("MESH_P35_SERVER_ADDRESS={address}");
        let executable = std::env::current_exe().unwrap();
        let mut child = lab
            .command(
                ns,
                Path::new("env"),
                &[
                    "GITHUB_ACTIONS=true",
                    "RUNNER_ENVIRONMENT=github-hosted",
                    "MESH_P35_SYNTHETIC=1",
                    &setting,
                    executable.to_str().unwrap(),
                    "--exact",
                    "namespace_server",
                    "--ignored",
                    "--nocapture",
                ],
            )
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .unwrap();
        let stdout = child.stdout.take().unwrap();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let mut sender = Some(sender);
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                if line.contains("P35_SERVER_READY") {
                    if let Some(sender) = sender.take() {
                        let _ = sender.send(());
                    }
                }
            }
        });
        let server = Self(Some(child));
        receiver
            .recv_timeout(Duration::from_secs(10))
            .expect("servidor sintético não iniciou");
        server
    }

    fn finish(mut self) {
        let status = self.0.take().unwrap().wait().unwrap();
        assert!(status.success(), "servidor sintético falhou");
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Directory(PathBuf);

impl Directory {
    fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("im-p35-evidence-{}-{nonce}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        fs::write(self.0.join(name), bytes).unwrap();
    }
}

impl Drop for Directory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
#[ignore = "servidor auxiliar exclusivo do teste em namespaces"]
fn namespace_server() {
    if !cfg!(target_os = "linux")
        || std::env::var("GITHUB_ACTIONS").as_deref() != Ok("true")
        || std::env::var("RUNNER_ENVIRONMENT").as_deref() != Ok("github-hosted")
        || std::env::var("MESH_P35_SYNTHETIC").as_deref() != Ok("1")
    {
        return;
    }
    let Ok(address) = std::env::var("MESH_P35_SERVER_ADDRESS") else {
        return;
    };
    let expected = match address.as_str() {
        "10.77.0.1:38035" | "10.77.0.2:38035" => 1,
        "10.88.0.2:38035" => 4,
        _ => panic!("endereço sintético inválido"),
    };
    let listener = TcpListener::bind(address).unwrap();
    listener.set_nonblocking(true).unwrap();
    println!("P35_SERVER_READY");
    std::io::stdout().flush().unwrap();
    let deadline = Instant::now() + Duration::from_secs(20);
    let mut accepted = 0;
    while accepted < expected && Instant::now() < deadline {
        match listener.accept() {
            Ok((stream, _)) => {
                drop(stream);
                accepted += 1;
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10))
            }
            Err(error) => panic!("{error}"),
        }
    }
    assert_eq!(accepted, expected, "conexões sintéticas ausentes");
}

#[test]
#[ignore = "requer namespaces exclusivos em runner GitHub hospedado"]
fn synthetic_namespaces() {
    let mut lab = Lab::new();
    let files = Directory::new();
    for (ns, name) in [(0, "build-guest.json"), (1, "peer-guest.json")] {
        let observation = lab.tool(ns, &["observe"], 0);
        let json: Value = serde_json::from_slice(&observation).unwrap();
        assert_eq!(json["schema"], 2);
        assert_eq!(json["guest_configuration_checks_passed"], true);
        files.write(name, &observation);
    }
    let a = Server::start(&lab, 0, "10.77.0.1:38035");
    let b = Server::start(&lab, 1, "10.77.0.2:38035");
    let d = Server::start(&lab, 3, "10.88.0.2:38035");
    for (id, source, role, address) in [
        ("build-peer", 0, "peer", "10.77.0.2:38035"),
        ("peer-build", 1, "peer", "10.77.0.1:38035"),
        ("build-host", 0, "host", "10.88.0.2:38035"),
        ("peer-host", 1, "host", "10.88.0.2:38035"),
        ("build-external", 0, "external", "10.88.0.2:38035"),
        ("peer-external", 1, "external", "10.88.0.2:38035"),
    ] {
        let report = lab.tool(source, &["probe", role, "guest", id, address, "1000"], 0);
        let json: Value = serde_json::from_slice(&report).unwrap();
        if role == "peer" {
            assert_eq!(json["outcome"], "connected");
        } else {
            assert_eq!(json["outcome"], "unreachable");
        }
        files.write(&format!("{id}-guest.json"), &report);
        if role != "peer" {
            let control = lab.tool(2, &["probe", role, "control", id, address, "1000"], 0);
            let json: Value = serde_json::from_slice(&control).unwrap();
            assert_eq!(json["outcome"], "connected");
            files.write(&format!("{id}-control.json"), &control);
        }
    }
    a.finish();
    b.finish();
    d.finish();
    files.write(
        "host-evidence.txt",
        b"Synthetic namespaces only; no Hyper-V host evidence.",
    );
    files.write(
        "manifest.json",
        include_str!("../p35-manifest.example.json").as_bytes(),
    );
    let output: Output = Command::new(env!("CARGO_BIN_EXE_mesh-lab-observe"))
        .arg("review")
        .arg(files.0.join("manifest.json"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "revisão sintética falhou: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let review: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(review["schema"], 2);
    assert_eq!(review["evidence_consistent"], true);
    assert_eq!(review["lab_acceptance"], "not_assessed");

    ip(&[
        "-n",
        &lab.names[0],
        "route",
        "add",
        "default",
        "via",
        "10.77.0.2",
        "dev",
        "eth0",
    ]);
    let rejected: Value = serde_json::from_slice(&lab.tool(0, &["observe"], 2)).unwrap();
    assert_eq!(rejected["counts"]["default_routes"], 1);
    ip(&["-n", &lab.names[0], "route", "del", "default"]);
    ip(&[
        "-n",
        &lab.names[0],
        "route",
        "add",
        "10.77.1.0/24",
        "dev",
        "eth0",
    ]);
    let rejected: Value = serde_json::from_slice(&lab.tool(0, &["observe"], 2)).unwrap();
    assert_eq!(rejected["counts"]["nonlocal_routes"], 1);
    ip(&[
        "-n",
        &lab.names[0],
        "route",
        "del",
        "10.77.1.0/24",
        "dev",
        "eth0",
    ]);
    ip(&[
        "-n",
        &lab.names[0],
        "rule",
        "add",
        "priority",
        "100",
        "table",
        "100",
    ]);
    let rejected: Value = serde_json::from_slice(&lab.tool(0, &["observe"], 2)).unwrap();
    assert!(rejected["counts"]["custom_rules"].as_u64().unwrap() > 0);
    lab.close();
}
