use std::collections::BTreeSet;
use std::io;
use std::net::ToSocketAddrs;
use std::process::Command;

fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v \"$1\" >/dev/null 2>&1", "sh", command])
        .status()
        .is_ok_and(|status| status.success())
}

fn host_from_target(target: &str) -> &str {
    let without_scheme = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
        .unwrap_or(target);
    let authority = without_scheme.split('/').next().unwrap_or(without_scheme);
    // Keep IPv6 literals intact; remove a port from ordinary hostnames and IPv4.
    if authority.starts_with('[') {
        authority
            .split_once(']')
            .map(|(host, _)| &host[1..])
            .unwrap_or(authority)
    } else {
        authority.split(':').next().unwrap_or(authority)
    }
}

fn resolve_target(host: &str) -> io::Result<Vec<String>> {
    if let Ok(ip) = host.parse::<std::net::IpAddr>() {
        return Ok(vec![ip.to_string()]);
    }
    let addresses = (host, 0)
        .to_socket_addrs()?
        .map(|address| address.ip().to_string())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    Ok(addresses)
}

fn scan_ports(ip: &str) -> io::Result<(Vec<(u16, String)>, String)> {
    println!("\n==> nmap -A -p- {ip}");
    let output = Command::new("nmap")
        .args(["-A", "-p-", "-oG", "-", ip])
        .output()?;
    print!("{}", String::from_utf8_lossy(&output.stdout));
    if !output.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&output.stderr));
    }

    let mut found = false;
    let mut web_ports = Vec::new();
    for line in String::from_utf8_lossy(&output.stdout).lines() {
        if let Some(ports) = line.split("Ports: ").nth(1) {
            for entry in ports.split(',') {
                let parts = entry.trim().split('/').collect::<Vec<_>>();
                if parts.len() >= 5 {
                    match parts[1] {
                        "open" => {
                            found = true;
                            println!("OPEN: port {}/{} ({})", parts[0], parts[2], parts[4]);
                            if let Ok(port) = parts[0].parse::<u16>() {
                                let service = parts[4].to_ascii_lowercase();
                                if service.contains("http") || matches!(port, 80 | 443 | 8000 | 8080 | 8443 | 8888) {
                                    web_ports.push((port, service));
                                }
                            }
                        }
                        "closed" | "filtered" => {
                            println!("{}: port {}/{}", parts[1].to_uppercase(), parts[0], parts[2]);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    if !found && output.status.success() {
        println!("Nmap reported no open TCP ports.");
    }
    if !output.status.success() {
        eprintln!("nmap exited with status {}", output.status);
    }
    let mut report = format!("### Nmap: {ip}\n\nCommand: `nmap -A -p- {ip}`\n\n```text\n{}", String::from_utf8_lossy(&output.stdout));
    if !output.stderr.is_empty() {
        report.push_str(&String::from_utf8_lossy(&output.stderr));
    }
    report.push_str("\n```\n\n");
    if !output.status.success() {
        report.push_str(&format!("Nmap exited with status {}.\n\n", output.status));
    }
    Ok((web_ports, report))
}

fn check_web(target: &str, host: &str, discovered_ports: &[(u16, String)]) -> String {
    if !command_exists("curl") {
        eprintln!("Skipping website checks: curl is not installed.");
        return "curl is not installed; website checks were skipped.\n".to_owned();
    }
    println!("\nWebsite checks:");
    let mut report = String::from("## Website checks\n\n");
    let mut found = false;
    let mut ports = vec![(80, "http".to_owned()), (443, "https".to_owned()), (8080, "http".to_owned()), (8443, "https".to_owned())];
    for (port, service) in discovered_ports {
        let scheme = if *port == 443 || service.contains("https") || service.contains("ssl") { "https" } else { "http" };
        if !ports.iter().any(|(known_port, _)| known_port == port) {
            ports.push((*port, scheme.to_owned()));
        }
    }
    for (port, scheme) in ports {
        // Preserve an explicitly supplied URL and path for the default web ports.
        let url = if (port == 80 && target.starts_with("http://"))
            || (port == 443 && target.starts_with("https://"))
        {
            target.to_owned()
        } else if port == 80 || port == 443 {
            format!("{scheme}://{host}")
        } else {
            format!("{scheme}://{host}:{port}")
        };
        let result = Command::new("curl")
            .args(["-sS", "-I", "-L", "--max-time", "8", "-o", "/dev/null", "-w", "%{http_code}", &url])
            .output();
        if let Ok(result) = result {
            let status = String::from_utf8_lossy(&result.stdout).trim().to_owned();
            if result.status.success() && status != "000" {
                found = true;
                println!("Website available at {url} (HTTP {status})");
                report.push_str(&format!("- Available: {url} (HTTP {status})\n"));
            }
        }
    }
    if !found {
        println!("No website responded on the common HTTP/HTTPS ports.");
        report.push_str("No website responded on the checked HTTP/HTTPS ports.\n");
    }
    report.push('\n');
    report
}

/// Resolves an IP, domain, or URL, scans every TCP port, and checks for web services.
pub fn recon(target: &str) {
    let target = target.trim();
    if target.is_empty() {
        eprintln!("Provide an IP address, domain, or URL.");
        return;
    }
    let host = host_from_target(target);
    if host.is_empty() || host.chars().any(char::is_whitespace) {
        eprintln!("Invalid target: {target}");
        return;
    }
    println!("Target: {target}\nHost: {host}");
    println!("Use this scan only for systems you are authorized to assess.");

    if !command_exists("nmap") {
        eprintln!("nmap is required. Run --setup to install the available tools.");
        return;
    }
    let addresses = match resolve_target(host) {
        Ok(addresses) if !addresses.is_empty() => addresses,
        Ok(_) => {
            eprintln!("No IP addresses found for {host}.");
            return;
        }
        Err(error) => {
            eprintln!("Could not resolve {host}: {error}");
            return;
        }
    };
    println!("Resolved IP address(es): {}", addresses.join(", "));

    let mut report = format!("# Azrael Recon Report\n\n- Target: `{target}`\n- Host: `{host}`\n- Resolved IPs: `{}`\n- Scan mode: Nmap aggressive detection, all TCP ports (`-A -p-`)\n\n", addresses.join(", "));
    report.push_str("## Port and service scan\n\n");
    let mut web_ports = Vec::new();
    for ip in &addresses {
        match scan_ports(ip) {
            Ok((ports, result)) => {
                web_ports.extend(ports);
                report.push_str(&result);
            }
            Err(error) => {
                eprintln!("Could not run nmap for {ip}: {error}");
                report.push_str(&format!("### Nmap: {ip}\n\nError: {error}\n\n"));
            }
        }
    }
    web_ports.sort_by_key(|(port, _)| *port);
    web_ports.dedup_by_key(|(port, _)| *port);
    report.push_str(&check_web(target, host, &web_ports));

    if command_exists("nuclei") {
        println!("\n==> nuclei -u {target}");
        report.push_str("## Nuclei vulnerability check\n\n```text\n");
        match Command::new("nuclei").args(["-u", target]).output() {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout);
                let stderr = String::from_utf8_lossy(&output.stderr);
                print!("{stdout}");
                eprint!("{stderr}");
                report.push_str(&stdout);
                report.push_str(&stderr);
                if output.status.success() {
                    println!("Nuclei vulnerability check completed.");
                } else {
                    eprintln!("nuclei exited with status {}.", output.status);
                    report.push_str(&format!("\nNuclei exited with status {}.\n", output.status));
                }
            }
            Err(error) => {
                eprintln!("Could not run nuclei: {error}");
                report.push_str(&format!("Could not run nuclei: {error}\n"));
            }
        }
        report.push_str("\n```\n");
    } else {
        eprintln!("Skipping vulnerability checks: nuclei is not installed.");
        report.push_str("## Nuclei vulnerability check\n\nNuclei is not installed; check skipped.\n");
    }

    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    let safe_target = host.chars().map(|character| {
        if character.is_ascii_alphanumeric() || character == '.' || character == '-' { character } else { '_' }
    }).collect::<String>();
    let filename = format!("azrael-recon-{safe_target}-{timestamp}.md");
    match std::fs::write(&filename, report) {
        Ok(()) => println!("\nReport saved to {filename}"),
        Err(error) => eprintln!("Could not save report {filename}: {error}"),
    }
}
