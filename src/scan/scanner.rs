use std::io;
use std::path::Path;
use std::process::{Command, ExitStatus};

// Automated Scanner for penetration testing tools. 
// This scanner will check for the presence of common tools used in penetration testing and provide options to install them if they are not found. 
// The scanner will also check for the presence of a supported package manager (pacman, yay, or apt-get) and use it to install any missing tools.

pub fn recon()