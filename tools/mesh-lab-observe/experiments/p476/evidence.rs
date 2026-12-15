use super::*;

fn extract<'a>(serial: &'a str, name: &str) -> R<&'a str> {
    let prefix = format!("P479_DOCUMENT {name} ");
    let mut lines = serial
        .lines()
        .filter_map(|line| line.trim().strip_prefix(&prefix));
    let document = lines.next().ok_or("documento ausente no guest")?;
    if lines.next().is_some() || !document.starts_with('{') || !document.ends_with('}') {
        return Err("documento de guest ambíguo".into());
    }
    Ok(document)
}

fn review(tool: &Path, command: &str, manifest: &Path) -> R<(Option<i32>, String)> {
    let output = Command::new(tool).arg(command).arg(manifest).output()?;
    Ok((output.status.code(), String::from_utf8(output.stdout)?))
}

fn positive_control(tool: &Path, role: &str, case: &str, address: &str) -> R<String> {
    let output = Command::new(tool)
        .args(["probe", role, "control", case, address, "1000"])
        .output()?;
    let report = String::from_utf8(output.stdout)?;
    if !output.status.success() || !report.contains("\"outcome\": \"connected\"") {
        return Err("controle positivo falhou".into());
    }
    Ok(report)
}

fn wait_for_controls(logs: &Path, left: &str) -> R<()> {
    let end = Instant::now() + Duration::from_secs(90);
    loop {
        let mut ready = true;
        for node in [left, "peer"] {
            match fs::read_to_string(logs.join(format!("observe-{node}.serial"))) {
                Ok(serial) if serial.contains("P479_CONTROLS_READY") => {}
                Ok(serial) if serial.contains("P476_GUEST_FAIL") => {
                    return Err("guest falhou antes dos controles".into());
                }
                Ok(_) => ready = false,
                Err(error) if error.kind() == io::ErrorKind::NotFound => ready = false,
                Err(error) => return Err(error.into()),
            }
        }
        if ready {
            return Ok(());
        }
        if Instant::now() >= end {
            return Err("guests não sinalizaram controles".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
}

pub(super) fn run(
    kernel: &Path,
    initrd: &Path,
    root: &Path,
    templates: &Path,
    tool: &Path,
) -> R<()> {
    fs::create_dir(root)?;
    fs::copy(
        templates.join("p35-dedicated-manifest.example.json"),
        root.join("manifest.json"),
    )?;
    fs::write(root.join("physical-evidence.txt"), b"Synthetic QEMU guests recreated per pair. Shared container and host. No physical evidence.\n")?;
    for (left, right, left_guest) in [
        ("build", "peer-a", "build"),
        ("build", "peer-b", "build"),
        ("peer-a", "peer-b", "peerleft"),
    ] {
        let dir = root.join(format!("{left}-{right}"));
        fs::create_dir(&dir)?;
        fs::copy(
            templates.join("p35-manifest.example.json"),
            dir.join("manifest.json"),
        )?;
        fs::write(
            dir.join("host-evidence.txt"),
            b"Synthetic local QEMU socket link and container loopback controls.\n",
        )?;
        let logs = dir.join("logs");
        let controls = boot_observers(kernel, initrd, &logs, left_guest, |controls| {
            wait_for_controls(&logs, left_guest)?;
            for source in ["build", "peer"] {
                for (index, role, address) in [
                    (0, "host", "192.0.2.1:49999"),
                    (1, "external", "192.0.2.2:49999"),
                ] {
                    let case = format!("{source}-{role}");
                    let report = positive_control(tool, role, &case, address)?;
                    let (_connection, _) = controls[index].accept()?;
                    fs::write(dir.join(format!("{case}-control.json")), report)?;
                }
            }
            Ok(())
        })?;
        for (guest, source, physical) in [(left_guest, "build", left), ("peer", "peer", right)] {
            let serial = fs::read_to_string(logs.join(format!("observe-{guest}.serial")))?;
            for name in [
                format!("{source}-guest.json"),
                format!(
                    "{source}-{}-guest.json",
                    if source == "build" { "peer" } else { "build" }
                ),
                format!("{source}-host-guest.json"),
                format!("{source}-external-guest.json"),
            ] {
                fs::write(dir.join(&name), extract(&serial, &name)?)?;
            }
            let capacity_path = root.join(format!("{physical}-capacity.json"));
            if !capacity_path.exists() {
                fs::write(capacity_path, extract(&serial, "capacity.json")?)?;
            }
        }
        let (status, report) = review(tool, "review", &dir.join("manifest.json"))?;
        if status != Some(0)
            || !report.contains("\"evidence_consistent\": true")
            || !report.contains("\"lab_acceptance\": \"not_assessed\"")
        {
            return Err(format!("revisão do par falhou: {report}").into());
        }
        drop(controls);
        println!("P479_PAIR_VERIFIED left={left} right={right}");
    }
    let manifest = root.join("manifest.json");
    let (status, report) = review(tool, "dedicated-review", &manifest)?;
    if status != Some(0)
        || !report.contains("\"evidence_consistent\": true")
        || !report.contains("\"capacity_planning_targets_met\": false")
        || !report.contains("\"lab_acceptance\": \"not_assessed\"")
    {
        return Err(format!("revisão dedicada falhou: {report}").into());
    }
    let probe = root.join("build-peer-a/build-peer-guest.json");
    let original = fs::read_to_string(&probe)?;
    let altered = original.replace("\"outcome\": \"connected\"", "\"outcome\": \"unreachable\"");
    if altered == original {
        return Err("sonda de controle não encontrada".into());
    }
    fs::write(&probe, altered)?;
    let negative = review(tool, "dedicated-review", &manifest);
    fs::write(&probe, original)?;
    let (status, report) = negative?;
    if status != Some(2)
        || !report.contains("\"evidence_consistent\": false")
        || !report.contains("pair_review_needs_review")
    {
        return Err("revisão aceitou sonda adulterada".into());
    }
    println!(
        "P479_DEDICATED_REVIEW_OK pairs=3 capacity=below_targets tamper=rejected lab=not_assessed"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_only_one_complete_document() {
        let serial = "boot\r\nP479_DOCUMENT build-guest.json {\"value\":1}\r\n";
        assert_eq!(
            extract(serial, "build-guest.json").unwrap(),
            "{\"value\":1}"
        );
        assert!(extract(serial, "peer-guest.json").is_err());
        assert!(extract(&format!("{serial}{serial}"), "build-guest.json").is_err());
        assert!(extract("P479_DOCUMENT x.json {", "x.json").is_err());
    }
}
