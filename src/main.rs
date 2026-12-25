use clap::Parser;
mod setup;
mod scan {
    pub mod report;
    pub mod scanner;
}
use setup::install_tools;



fn setup_environment() {
    let tools = ["git", "curl", "wget", "sqlmap", "nmap", "subfinder", "tcpdump", "netcat", "nikto", "ffuf", "gobuster", "nuclei", "dirb", "gau", "waybackurls", "dig", "whois", "dnslookup", "masscan", "amass", "gitleaks"];
    match install_tools(&tools) {
        Ok(true) => println!("Tools installed successfully."),
        Ok(false) => eprintln!("Setup finished with one or more installation failures."),
        Err(e) => eprintln!("Error during installation: {}", e),
    }
}


#[derive(Parser)]
struct Args{
    #[arg(short = 's', long = "setup", help = "Setup the environment by installing necessary tools")]
    setup: bool,
    #[arg(long = "recon", value_name = "TARGET", help = "Run reconnaissance tools against an authorized domain or IP")]
    recon: Option<String>,
}

fn main() {
    let args = Args::parse();
    if args.setup {
        setup_environment();
    }
    if let Some(target) = args.recon {
        scan::scanner::recon(&target);
    }
}
