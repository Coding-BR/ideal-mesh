use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};

mod evidence;

type R<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

fn pad(out: &mut Vec<u8>) {
    while !out.len().is_multiple_of(4) {
        out.push(0);
    }
}

fn entry(out: &mut Vec<u8>, ino: u32, name: &str, mode: u32, data: &[u8], major: u32, minor: u32) {
    let fields = [
        ino,
        mode,
        0,
        0,
        1,
        0,
        data.len() as u32,
        0,
        0,
        major,
        minor,
        name.len() as u32 + 1,
        0,
    ];
    out.extend_from_slice(b"070701");
    for field in fields {
        out.extend_from_slice(format!("{field:08x}").as_bytes());
    }
    out.extend_from_slice(name.as_bytes());
    out.push(0);
    pad(out);
    out.extend_from_slice(data);
    pad(out);
}

fn append_extra(archive: &mut Vec<u8>, root: &Path, directory: &Path, ino: &mut u32) -> R<()> {
    let mut paths = fs::read_dir(directory)?
        .map(|item| item.map(|item| item.path()))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    for path in paths {
        let name = path.strip_prefix(root)?.to_str().ok_or("nome inválido")?;
        let kind = fs::symlink_metadata(&path)?.file_type();
        if kind.is_dir() {
            if name != "bin" {
                entry(archive, *ino, name, 0o040755, &[], 0, 0);
                *ino += 1;
            }
            append_extra(archive, root, &path, ino)?;
        } else if kind.is_file() {
            entry(archive, *ino, name, 0o100755, &fs::read(&path)?, 0, 0);
            *ino += 1;
        } else {
            return Err("entrada extra deve ser arquivo ou diretório regular".into());
        }
    }
    Ok(())
}

fn pack(busybox: &Path, module: &Path, output: &Path, extra: Option<&Path>) -> R<()> {
    let mut archive = Vec::new();
    for (i, dir) in ["bin", "dev", "proc", "sys", "tmp"].into_iter().enumerate() {
        entry(&mut archive, i as u32 + 1, dir, 0o040755, &[], 0, 0);
    }
    entry(&mut archive, 6, "dev/console", 0o020600, &[], 5, 1);
    entry(
        &mut archive,
        7,
        "init",
        0o100755,
        &fs::read(env::current_exe()?)?,
        0,
        0,
    );
    entry(
        &mut archive,
        8,
        "bin/busybox",
        0o100755,
        &fs::read(busybox)?,
        0,
        0,
    );
    entry(
        &mut archive,
        9,
        "e1000.ko",
        0o100644,
        &fs::read(module)?,
        0,
        0,
    );
    let mut ino = 10;
    if let Some(root) = extra {
        append_extra(&mut archive, root, root, &mut ino)?;
    }
    entry(&mut archive, ino, "TRAILER!!!", 0, &[], 0, 0);
    fs::write(output, archive)?;
    Ok(())
}

fn busy(args: &[&str]) -> R<()> {
    let status = Command::new("/bin/busybox").args(args).status()?;
    if !status.success() {
        return Err(format!("busybox falhou em {}", args[0]).into());
    }
    Ok(())
}

fn observer(args: &[&str], expected: i32) -> R<String> {
    let output = Command::new("/bin/mesh-lab-observe")
        .env("PATH", "/bin")
        .args(args)
        .output()?;
    if output.status.code() != Some(expected) {
        return Err(format!(
            "observador terminou com {}: {} {}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn document(name: &str, report: &str) {
    let compact: String = report.lines().map(str::trim).collect();
    println!("P479_DOCUMENT {name} {compact}");
}

fn observer_guest(node: &str) -> R<()> {
    let (mac, address, peer, source, target, profile) = match node {
        "build" => (
            "52:54:00:00:04:01",
            "10.77.4.1/30",
            "10.77.4.2:4000",
            "build",
            "peer",
            "build",
        ),
        "peerleft" => (
            "52:54:00:00:04:01",
            "10.77.4.1/30",
            "10.77.4.2:4000",
            "build",
            "peer",
            "peer",
        ),
        "peer" => (
            "52:54:00:00:04:02",
            "10.77.4.2/30",
            "10.77.4.1:4000",
            "peer",
            "build",
            "peer",
        ),
        _ => return Err("nó do observador desconhecido".into()),
    };
    busy(&["ip", "link", "set", "lo", "up"])?;
    let mut interface = None;
    for item in fs::read_dir("/sys/class/net")? {
        let item = item?;
        if fs::read_to_string(item.path().join("address"))?.trim() == mac {
            interface = Some(
                item.file_name()
                    .into_string()
                    .map_err(|_| "interface inválida")?,
            );
        }
    }
    let interface = interface.ok_or("interface do observador ausente")?;
    busy(&["ip", "link", "set", "dev", &interface, "up"])?;
    busy(&["ip", "addr", "add", address, "dev", &interface])?;
    let end = Instant::now() + Duration::from_secs(30);
    while fs::read_to_string(format!("/sys/class/net/{interface}/carrier"))?.trim() != "1" {
        if Instant::now() >= end {
            return Err("enlace sintético sem portadora".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
    let end = Instant::now() + Duration::from_secs(15);
    loop {
        let addresses = fs::read_to_string("/proc/net/if_inet6")?;
        let ready = addresses.lines().any(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            fields.len() == 6
                && fields[5] == interface
                && u32::from_str_radix(fields[4], 16).is_ok_and(|flags| flags & 0x40 == 0)
        });
        if ready {
            break;
        }
        if Instant::now() >= end {
            return Err("endereço IPv6 local ainda não disponível".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
    let baseline = observer(&["observe"], 0)?;
    if !baseline.contains("\"guest_configuration_checks_passed\": true")
        || !baseline.contains("\"lab_acceptance\": \"not_assessed\"")
        || baseline.contains("10.77.4.")
        || baseline.contains(&interface)
    {
        return Err("observação privada inválida".into());
    }
    document(&format!("{source}-guest.json"), &baseline);
    busy(&["mount", "-t", "tmpfs", "-o", "size=64m", "tmpfs", "/tmp"])?;
    let capacity = observer(&["capacity", profile, "/tmp"], 2)?;
    if !capacity.contains("\"planning_targets_met\": false") {
        return Err("capacidade sintética inesperada".into());
    }
    document("capacity.json", &capacity);
    let listener = TcpListener::bind("0.0.0.0:4000")?;
    listener.set_nonblocking(true)?;
    let server = thread::spawn(move || -> R<()> {
        let end = Instant::now() + Duration::from_secs(120);
        let mut accepted = 0;
        while accepted < 2 && Instant::now() < end {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
                    let mut request = [0; 4];
                    let n = stream.read(&mut request)?;
                    if n > 0 {
                        stream.read_exact(&mut request[n..])?;
                        if &request != b"PING" {
                            return Err("pedido inválido".into());
                        }
                        stream.write_all(b"PONG")?;
                    }
                    accepted += 1;
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50))
                }
                Err(e) => return Err(e.into()),
            }
        }
        if accepted != 2 {
            return Err("sondas de entrada incompletas".into());
        }
        Ok(())
    });
    let end = Instant::now() + Duration::from_secs(120);
    let peer_case = format!("{source}-{target}");
    loop {
        let report = observer(&["probe", "peer", "guest", &peer_case, peer, "1000"], 0)?;
        if report.contains("\"outcome\": \"connected\"") {
            document(&format!("{peer_case}-guest.json"), &report);
            break;
        }
        if Instant::now() >= end {
            return Err("sonda do peer falhou".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
    let mut stream = TcpStream::connect_timeout(&peer.parse()?, Duration::from_secs(5))?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.write_all(b"PING")?;
    let mut reply = [0; 4];
    stream.read_exact(&mut reply)?;
    if &reply != b"PONG" {
        return Err("resposta inválida".into());
    }
    server.join().map_err(|_| "servidor interrompido")??;
    for (role, address) in [("host", "192.0.2.1:49999"), ("external", "192.0.2.2:49999")] {
        let label = format!("{source}-{role}");
        let report = observer(&["probe", role, "guest", &label, address, "1000"], 0)?;
        if !report.contains("\"outcome\": \"unreachable\"") {
            return Err("controle negativo inconclusivo".into());
        }
        document(&format!("{label}-guest.json"), &report);
    }
    println!("P479_CONTROLS_READY");
    thread::sleep(Duration::from_secs(5));
    busy(&["ip", "route", "add", "default", "dev", &interface])?;
    let rejected = observer(&["observe"], 2);
    busy(&["ip", "route", "del", "default", "dev", &interface])?;
    let rejected = rejected?;
    if !rejected.contains("\"guest_configuration_checks_passed\": false")
        || !rejected.contains("\"default_routes\": 1")
    {
        return Err("rota padrão não rejeitada".into());
    }
    println!(
        "P477_GUEST_OK node={node} observe=pass peer=connected controls=unreachable default=rejected"
    );
    Ok(())
}

fn guest() -> R<()> {
    busy(&["mount", "-t", "proc", "proc", "/proc"])?;
    busy(&["mount", "-t", "sysfs", "sysfs", "/sys"])?;
    busy(&["mount", "-t", "devtmpfs", "devtmpfs", "/dev"])?;
    busy(&["insmod", "/e1000.ko"])?;
    let cmdline = fs::read_to_string("/proc/cmdline")?;
    let node = cmdline
        .split_whitespace()
        .find_map(|s| s.strip_prefix("mesh.node="))
        .ok_or("nó ausente")?;
    if let Some(node) = node.strip_prefix("observe-") {
        return observer_guest(node);
    }
    let links: [(&str, &str, &str); 2] = match node {
        "build" => [
            ("52:54:00:00:01:01", "10.77.1.1/30", "10.77.1.2:4000"),
            ("52:54:00:00:02:01", "10.77.2.1/30", "10.77.2.2:4000"),
        ],
        "peer-a" => [
            ("52:54:00:00:01:02", "10.77.1.2/30", "10.77.1.1:4000"),
            ("52:54:00:00:03:01", "10.77.3.1/30", "10.77.3.2:4000"),
        ],
        "peer-b" => [
            ("52:54:00:00:02:02", "10.77.2.2/30", "10.77.2.1:4000"),
            ("52:54:00:00:03:02", "10.77.3.2/30", "10.77.3.1:4000"),
        ],
        _ => return Err("nó desconhecido".into()),
    };
    busy(&["ip", "link", "set", "lo", "up"])?;
    for (mac, address, _) in links {
        let mut interface = None;
        for item in fs::read_dir("/sys/class/net")? {
            let item = item?;
            if fs::read_to_string(item.path().join("address"))?.trim() == mac {
                interface = Some(
                    item.file_name()
                        .into_string()
                        .map_err(|_| "interface inválida")?,
                );
                break;
            }
        }
        let interface = interface.ok_or("interface sintética ausente")?;
        busy(&["ip", "link", "set", "dev", &interface, "up"])?;
        busy(&["ip", "addr", "add", address, "dev", &interface])?;
    }
    if fs::read_dir("/sys/class/net")?.count() != 3 {
        return Err("quantidade inesperada de interfaces".into());
    }
    let routes = fs::read_to_string("/proc/net/route")?;
    if routes
        .lines()
        .skip(1)
        .any(|line| line.split_whitespace().nth(1) == Some("00000000"))
    {
        return Err("rota IPv4 padrão presente".into());
    }
    let routes6 = fs::read_to_string("/proc/net/ipv6_route")?;
    for line in routes6.lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields.len() < 10 {
            return Err("rota IPv6 inválida".into());
        }
        let flags = u32::from_str_radix(fields[8], 16)?;
        if fields[0].bytes().all(|b| b == b'0') && fields[1] == "00" && flags & 0x200 == 0 {
            return Err("rota IPv6 padrão utilizável presente".into());
        }
    }
    let listener = TcpListener::bind("0.0.0.0:4000")?;
    listener.set_nonblocking(true)?;
    let server = thread::spawn(move || -> R<()> {
        let end = Instant::now() + Duration::from_secs(120);
        let mut seen = BTreeSet::new();
        while seen.len() < 2 && Instant::now() < end {
            match listener.accept() {
                Ok((mut stream, addr)) => {
                    stream.set_read_timeout(Some(Duration::from_secs(3)))?;
                    let mut request = [0; 4];
                    stream.read_exact(&mut request)?;
                    if &request != b"PING" {
                        return Err("pedido sintético inválido".into());
                    }
                    stream.write_all(b"PONG")?;
                    seen.insert(addr.ip());
                }
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(50))
                }
                Err(e) => return Err(e.into()),
            }
        }
        if seen.len() != 2 {
            return Err("pares de entrada incompletos".into());
        }
        Ok(())
    });
    for (_, _, peer) in links {
        let addr: SocketAddr = peer.parse()?;
        let end = Instant::now() + Duration::from_secs(120);
        loop {
            if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(1)) {
                stream.set_read_timeout(Some(Duration::from_secs(3)))?;
                stream.write_all(b"PING")?;
                let mut response = [0; 4];
                stream.read_exact(&mut response)?;
                if &response != b"PONG" {
                    return Err("resposta sintética inválida".into());
                }
                break;
            }
            if Instant::now() >= end {
                return Err("peer inacessível".into());
            }
            thread::sleep(Duration::from_millis(200));
        }
    }
    server.join().map_err(|_| "servidor interrompido")??;
    for addr in ["192.0.2.1:49999", "192.0.2.2:49999"] {
        let result = TcpStream::connect_timeout(&addr.parse()?, Duration::from_secs(2));
        match result {
            Err(e) if matches!(e.raw_os_error(), Some(101 | 113)) => {}
            _ => return Err("controle negativo inconclusivo".into()),
        }
    }
    println!("P476_GUEST_OK node={node} peers=2 denied=2 ipv4_default=0 ipv6_default=0");
    Ok(())
}

struct Vm(Child);
impl Drop for Vm {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn wait_listener(port: u16) -> R<()> {
    let end = Instant::now() + Duration::from_secs(15);
    while Instant::now() < end {
        let tcp = fs::read_to_string("/proc/net/tcp")?;
        let endpoint = format!("0100007F:{port:04X}");
        if tcp.lines().any(|line| {
            let fields: Vec<_> = line.split_whitespace().collect();
            fields.len() > 3 && fields[1] == endpoint && fields[3] == "0A"
        }) {
            return Ok(());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Err("socket interno não abriu".into())
}

fn launch(
    kernel: &Path,
    initrd: &Path,
    logs: &Path,
    node: &str,
    net: &[(&str, &str, &str)],
) -> R<Vm> {
    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args([
        "-no-user-config",
        "-nodefaults",
        "-machine",
        "pc",
        "-accel",
        "tcg",
        "-cpu",
        "qemu64",
        "-m",
        "256M",
        "-smp",
        "1",
        "-display",
        "none",
        "-monitor",
        "none",
        "-no-reboot",
        "-kernel",
    ])
    .arg(kernel)
    .arg("-initrd")
    .arg(initrd)
    .arg("-append")
    .arg(format!(
        "console=ttyS0 quiet panic=1 rdinit=/init mesh.node={node}"
    ))
    .arg("-serial")
    .arg(format!(
        "file:{}",
        logs.join(format!("{node}.serial")).display()
    ))
    .stderr(Stdio::from(fs::File::create(
        logs.join(format!("{node}.stderr")),
    )?))
    .stdout(Stdio::null());
    for (id, endpoint, mac) in net {
        cmd.arg("-netdev")
            .arg(format!("socket,id={id},{endpoint}"))
            .arg("-device")
            .arg(format!("e1000,netdev={id},mac={mac}"));
    }
    Ok(Vm(cmd.spawn()?))
}

fn controls() -> R<Vec<TcpListener>> {
    let mut controls = Vec::new();
    for addr in ["192.0.2.1:49999", "192.0.2.2:49999"] {
        let listener = TcpListener::bind(addr)?;
        let _client = TcpStream::connect(addr)?;
        let (_accepted, _) = listener.accept()?;
        controls.push(listener);
    }
    Ok(controls)
}

fn wait_vms(vms: &mut [Vm]) -> R<()> {
    let end = Instant::now() + Duration::from_secs(180);
    loop {
        let mut done = true;
        for vm in &mut *vms {
            match vm.0.try_wait()? {
                None => done = false,
                Some(status) if !status.success() => return Err("QEMU terminou com erro".into()),
                Some(_) => {}
            }
        }
        if done {
            return Ok(());
        }
        if Instant::now() >= end {
            return Err("tempo das VMs esgotado".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
}

fn boot_observers(
    kernel: &Path,
    initrd: &Path,
    logs: &Path,
    left: &str,
    during: impl FnOnce(&[TcpListener]) -> R<()>,
) -> R<Vec<TcpListener>> {
    fs::create_dir(logs)?;
    let controls = controls()?;
    let mut vms = Vec::new();
    vms.push(launch(
        kernel,
        initrd,
        logs,
        &format!("observe-{left}"),
        &[("n1", "listen=127.0.0.1:15001", "52:54:00:00:04:01")],
    )?);
    wait_listener(15001)?;
    vms.push(launch(
        kernel,
        initrd,
        logs,
        "observe-peer",
        &[("n1", "connect=127.0.0.1:15001", "52:54:00:00:04:02")],
    )?);
    during(&controls)?;
    for vm in &mut vms {
        if vm.0.try_wait()?.is_some() {
            return Err("guest encerrou antes dos controles".into());
        }
    }
    wait_vms(&mut vms)?;
    for node in [left, "peer"] {
        let serial = fs::read_to_string(logs.join(format!("observe-{node}.serial")))?;
        if !serial.contains(&format!("P477_GUEST_OK node={node} observe=pass peer=connected controls=unreachable default=rejected")) {
            return Err(format!("observador {node} sem confirmação, consulte os logs").into());
        }
    }
    Ok(controls)
}

fn run_observer(kernel: &Path, initrd: &Path, logs: &Path) -> R<()> {
    let controls = boot_observers(kernel, initrd, logs, "build", |_| Ok(()))?;
    drop(controls);
    for node in ["build", "peer"] {
        println!(
            "P477_GUEST_VERIFIED node={node} observe=pass peer=connected controls=unreachable default=rejected"
        );
    }
    println!("P477_OBSERVER_OK guests=2 controls=2");
    Ok(())
}

fn run(kernel: &Path, initrd: &Path, logs: &Path) -> R<()> {
    fs::create_dir(logs)?;
    let controls = controls()?;
    let mut vms = Vec::new();
    vms.push(launch(
        kernel,
        initrd,
        logs,
        "build",
        &[
            ("n1", "listen=127.0.0.1:15001", "52:54:00:00:01:01"),
            ("n2", "listen=127.0.0.1:15002", "52:54:00:00:02:01"),
        ],
    )?);
    wait_listener(15001)?;
    wait_listener(15002)?;
    vms.push(launch(
        kernel,
        initrd,
        logs,
        "peer-a",
        &[
            ("n1", "connect=127.0.0.1:15001", "52:54:00:00:01:02"),
            ("n3", "listen=127.0.0.1:15003", "52:54:00:00:03:01"),
        ],
    )?);
    wait_listener(15003)?;
    vms.push(launch(
        kernel,
        initrd,
        logs,
        "peer-b",
        &[
            ("n2", "connect=127.0.0.1:15002", "52:54:00:00:02:02"),
            ("n3", "connect=127.0.0.1:15003", "52:54:00:00:03:02"),
        ],
    )?);
    wait_vms(&mut vms)?;
    for node in ["build", "peer-a", "peer-b"] {
        let serial = fs::read_to_string(logs.join(format!("{node}.serial")))?;
        if !serial.contains(&format!(
            "P476_GUEST_OK node={node} peers=2 denied=2 ipv4_default=0 ipv6_default=0"
        )) {
            return Err(format!("guest {node} sem confirmação, consulte os logs").into());
        }
        println!("P476_GUEST_VERIFIED node={node} peers=2 denied=2 ipv4_default=0 ipv6_default=0");
    }
    drop(controls);
    println!("P476_TOPOLOGY_OK guests=3 pairs=3 controls=2");
    Ok(())
}

fn main() {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let result = match args.first().and_then(|s| s.to_str()) {
        Some("pack") if args.len() == 4 => pack(&args[1], &args[2], &args[3], None),
        Some("pack-extra") if args.len() == 5 => pack(&args[1], &args[2], &args[3], Some(&args[4])),
        Some("run") if args.len() == 4 => run(&args[1], &args[2], &args[3]),
        Some("run-observer") if args.len() == 4 => run_observer(&args[1], &args[2], &args[3]),
        Some("run-evidence") if args.len() == 6 => {
            evidence::run(&args[1], &args[2], &args[3], &args[4], &args[5])
        }
        _ if std::process::id() == 1 => {
            if let Err(error) = guest() {
                eprintln!("P476_GUEST_FAIL {error}");
            }
            let _ = busy(&["poweroff", "-f"]);
            loop {
                thread::sleep(Duration::from_secs(60));
            }
        }
        _ => {
            eprintln!(
                "uso: probe pack[-extra] BUSYBOX MODULO SAIDA [DIRETORIO] | probe run|run-observer KERNEL INITRD LOGS | probe run-evidence KERNEL INITRD DIRETORIO MODELOS OBSERVADOR"
            );
            std::process::exit(2);
        }
    };
    if let Err(error) = result {
        eprintln!("P476_FAIL {error}");
        std::process::exit(1);
    }
}
