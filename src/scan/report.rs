use std::io;

/// Collects the output and metadata for one reconnaissance run and writes it as Markdown.
pub struct ReconReport {
    contents: String,
}

impl ReconReport {
    pub fn new(target: &str, host: &str, addresses: &[String]) -> Self {
        Self {
            contents: format!(
                "# Azrael Recon Report\n\n- Target: `{target}`\n- Host: `{host}`\n- Resolved IPs: `{}`\n- Scan mode: Nmap aggressive detection, all TCP ports (`-A -p-`)\n\n",
                addresses.join(", ")
            ),
        }
    }

    pub fn add(&mut self, section: &str) {
        self.contents.push_str(section);
    }

    pub fn save(self, host: &str) -> io::Result<String> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default();
        let safe_target = host
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || character == '.' || character == '-' {
                    character
                } else {
                    '_'
                }
            })
            .collect::<String>();
        let filename = format!("azrael-recon-{safe_target}-{timestamp}.md");
        std::fs::write(&filename, self.contents)?;
        Ok(filename)
    }
}
