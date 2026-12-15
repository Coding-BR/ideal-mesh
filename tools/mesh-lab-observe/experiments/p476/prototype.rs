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

fn pack(busybox: &Path, module: &Path, output: &Path) -> R<()> {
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
    entry(&mut archive, 10, "TRAILER!!!", 0, &[], 0, 0);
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

fn run(kernel: &Path, initrd: &Path, logs: &Path) -> R<()> {
    fs::create_dir(logs)?;
    let mut controls = Vec::new();
    for addr in ["192.0.2.1:49999", "192.0.2.2:49999"] {
        let listener = TcpListener::bind(addr)?;
        let _client = TcpStream::connect(addr)?;
        let (_accepted, _) = listener.accept()?;
        controls.push(listener);
    }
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
    let end = Instant::now() + Duration::from_secs(180);
    loop {
        let mut done = true;
        for vm in &mut vms {
            match vm.0.try_wait()? {
                None => done = false,
                Some(status) if !status.success() => return Err("QEMU terminou com erro".into()),
                Some(_) => {}
            }
        }
        if done {
            break;
        }
        if Instant::now() >= end {
            return Err("tempo das VMs esgotado".into());
        }
        thread::sleep(Duration::from_millis(200));
    }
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
        Some("pack") if args.len() == 4 => pack(&args[1], &args[2], &args[3]),
        Some("run") if args.len() == 4 => run(&args[1], &args[2], &args[3]),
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
            eprintln!("uso: probe pack BUSYBOX MODULO SAIDA | probe run KERNEL INITRD LOGS");
            std::process::exit(2);
        }
    };
    if let Err(error) = result {
        eprintln!("P476_FAIL {error}");
        std::process::exit(1);
    }
}
