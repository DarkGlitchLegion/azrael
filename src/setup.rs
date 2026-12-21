use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus};

#[derive(Clone, Copy)]
enum PackageManager {
    Pacman,
    Yay,
    Apt,
}

impl PackageManager {
    fn detect() -> Option<Self> {
        // Prefer the AUR helper when available so packages outside the official
        // Arch repositories can be installed too.
        if Path::new("/usr/bin/yay").exists() || command_exists("yay") {
            Some(Self::Yay)
        } else if Path::new("/usr/bin/pacman").exists() || command_exists("pacman") {
            Some(Self::Pacman)
        } else if Path::new("/usr/bin/apt-get").exists() || command_exists("apt-get") {
            Some(Self::Apt)
        } else {
            None
        }
    }

    fn package_name(self, tool: &str) -> &str {
        match (self, tool) {
            (Self::Pacman | Self::Yay, "netcat") => "openbsd-netcat",
            (Self::Apt, "netcat") => "netcat-openbsd",
            (Self::Apt, "go") => "golang-go",
            _ => tool,
        }
    }

    fn install(self, packages: &[String]) -> io::Result<ExitStatus> {
        let mut command = match self {
            Self::Pacman => {
                let mut command = Command::new("sudo");
                command.args(["pacman", "-S", "--needed", "--noconfirm"]);
                command
            }
            Self::Yay => {
                let mut command = Command::new("yay");
                command.args(["-S", "--needed", "--noconfirm"]);
                command
            }
            Self::Apt => {
                let mut command = Command::new("sudo");
                command.args(["apt-get", "install", "-y"]);
                command
            }
        };
        command.args(packages).status()
    }
}

fn command_exists(command: &str) -> bool {
    Command::new("sh")
        .args(["-c", "command -v \"$1\" >/dev/null 2>&1", "sh", command])
        .status()
        .is_ok_and(|status| status.success())
}

/// Installs the requested tools through the detected package manager.
pub fn install_tools(tools: &[&str]) -> io::Result<bool> {
    let manager = PackageManager::detect().ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "No supported package manager found (pacman, yay, or apt-get)")
    })?;

    let packages = tools
        .iter()
        .map(|tool| manager.package_name(tool).to_owned())
        .collect::<Vec<_>>();

    match manager.install(&packages) {
        Ok(status) => Ok(status.success()),
        Err(error) => Err(error),
    }
}
