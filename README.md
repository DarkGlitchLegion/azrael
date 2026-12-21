# Azrael

Azrael is a work in progress for an automated reconnaissance and reporting workflow. The goal is to help security researchers, penetration testers, and bug bounty hunters spend less time wiring tools together and more time reviewing useful results.

## Purpose

Reconnaissance often means running several tools, keeping track of their output, and turning that output into notes another person can understand. Azrael aims to bring those steps into one command line application. Its intended workflow is to collect information about an authorized target, organize findings, and produce a report that is easier to review and share.

Azrael is currently at an early stage. The existing CLI has a setup option that attempts to install a list of common security and networking tools through a supported package manager. The scanner module is only a placeholder: automated recon orchestration and report generation are not implemented yet.

## Current setup

The `--setup` (`-s`) option requests installation of these tools:

- `git`, `curl`, `wget`
- `sqlmap`, `nmap`, `subfinder`, `tcpdump`, `netcat`
- `nikto`, `ffuf`, `gobuster`, `nuclei`, `dirb`
- `gau`, `waybackurls`, `dig`, `whois`, `dnslookup`, `masscan`, `amass`, `gitleaks`

The installer currently detects `yay`, `pacman`, or `apt-get`. It maps `netcat` to the package name used by the detected manager. Package availability and names vary between distributions and enabled repositories, so an installation may fail if a requested package cannot be found.

## Requirements

- Rust and Cargo
- A supported package manager: `yay`, `pacman`, or `apt-get`
- Permission to install system packages when the package manager requests it

## Build and run

Clone the repository, then run the CLI from the project directory:

```sh
cargo run -- --setup
```

The short option is also available:

```sh
cargo run -- -s
```

These commands currently run the environment setup path. They do not perform a reconnaissance scan yet.

## Planned direction

The long-term goal is an **autonomous reconnaissance engine** that can coordinate a configurable set of tools, adapt later steps to discovered assets, and assemble the results into a useful report. Automation should remain visible and controllable: operators should be able to review the target scope, enabled checks, and actions before a run.

The project is intended to grow toward this workflow, including:

1. Accepting and validating authorized target inputs.
2. Running selected discovery and scanning tools in a controlled sequence.
3. Saving raw output alongside normalized results, with clear provenance.
4. Deduplicating and correlating domains, hosts, URLs, ports, and findings.
5. Producing readable reports in formats such as Markdown, HTML, or JSON.
6. Supporting reusable profiles so researchers can choose which checks to run.

These are goals, not features available in the current implementation. Future releases should make scan scope and potentially disruptive checks explicit, and should avoid running active tests without clear operator intent.

## Responsible use

Use Azrael only on systems you own or have explicit permission to assess, and follow the target's scope and program rules. Some third-party tools can send active probes or affect a service. The operator is responsible for choosing appropriate targets, options, and request rates.

## Contributing

Azrael is under active development. Issues and pull requests describing reproducible problems, proposed features, or documentation improvements are welcome. Please include the operating system, package manager, and relevant command output when reporting setup problems.

## License

See [LICENSE](LICENSE) for the project's license.
