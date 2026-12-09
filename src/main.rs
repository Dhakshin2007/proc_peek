use clap::Parser;
use dialoguer::{Confirm, FuzzySelect};
use std::fmt;
use std::path::PathBuf;
use sysinfo::{Pid, ProcessesToUpdate, System};

// CLI arguments using clap
#[derive(Parser)]
#[command(
    name = "proc-peek",
    version,
    about = "Find and kill processes running on local ports"
)]

struct Args {
    // Optional port number like `proc-peek 3000`
    port: Option<u16>,

    // Print all open ports and exit
    #[arg(short, long)]
    list: bool,

    // Skip the "Are you sure?" question
    #[arg(short = 'y', long)]
    yes: bool,
}

// Struct to store details about a process using a port
#[derive(Clone)]
struct PortInfo {
    port: u16,
    pid: u32,
    name: String,
    memory_mb: u64,
    folder: Option<PathBuf>,
}

// How each line should look in the terminal menu
impl fmt::Display for PortInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Get just the folder name from the full path
        let folder_name = match &self.folder {
            Some(path) => match path.file_name() {
                Some(name) => name.to_str().unwrap_or("-"),
                None => "-",
            },
            None => "-",
        };

        write!(
            f,
            ":{:<5} | {:<16} | PID {:<7} | {:>4} MB | dir: {}",
            self.port, self.name, self.pid, self.memory_mb, folder_name
        )
    }
}

// Fetch all listening ports and match them with process info
fn fetch_open_ports() -> Vec<PortInfo> {
    let active_ports = match listeners::get_all() {
        Ok(list) => list,
        Err(e) => {
            println!("Error reading ports: {}", e);
            return Vec::new();
        }
    };

    let mut sys = match System::new() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Failed to initialize system info: {e}");
            return Vec::new();
        }
    };
    sys.refresh_processes(ProcessesToUpdate::All, true);

    let mut port_list: Vec<PortInfo> = Vec::new();

    for item in active_ports {
        let port = item.socket.port();
        let pid = item.process.pid;

        // Avoid adding duplicates (like IPv4 and IPv6 on the same port)
        let mut already_exists = false;
        for existing in &port_list {
            if existing.port == port && existing.pid == pid {
                already_exists = true;
                break;
            }
        }
        if already_exists {
            continue;
        }

        // Look up RAM usage and folder path from sysinfo
        let mut name = item.process.name;
        let mut memory_mb = 0;
        let mut folder = None;

        if let Some(process) = sys.process(Pid::from_u32(pid)) {
            name = process.name().to_string_lossy().to_string();
            memory_mb = process.memory() / (1024 * 1024);
            if let Some(cwd) = process.cwd() {
                folder = Some(cwd.to_path_buf());
            }
        }

        port_list.push(PortInfo {
            port,
            pid,
            name,
            memory_mb,
            folder,
        });
    }

    // Sort by port number from smallest to largest
    port_list.sort_by_key(|p| p.port);
    port_list
}

// Ask for confirmation and kill the selected process
fn stop_process(target: &PortInfo, skip_prompt: bool) {
    if !skip_prompt {
        let question = format!(
            "Do you want to kill {} (PID {}) on port :{}?",
            target.name, target.pid, target.port
        );

        let answer = Confirm::new()
            .with_prompt(question)
            .default(true)
            .interact()
            .unwrap_or(false);

        if !answer {
            println!("Cancelled.");
            return;
        }
    }

    let mut sys = match System::new() {
    Ok(s) => s,
    Err(e) => {
        eprintln!("Failed to initialize system info: {e}");
        return;
    }
};
    sys.refresh_processes(ProcessesToUpdate::All, true);

    if let Some(process) = sys.process(Pid::from_u32(target.pid)) {
        if process.kill() {
            println!(
                "Successfully killed {} (PID {}) on port :{}",
                target.name, target.pid, target.port
            );
        } else {
            println!(
                "Failed to kill PID {}. You might need admin/sudo permissions.",
                target.pid
            );
        }
    } else {
        println!("Process PID {} is already closed.", target.pid);
    }
}

fn main() {
    let args = Args::parse();
    let ports = fetch_open_ports();

    if ports.is_empty() {
        println!("No active listening ports found.");
        return;
    }

    // Option 1: Just print the list (`proc-peek --list`)
    if args.list {
        for p in &ports {
            println!("{}", p);
        }
        return;
    }

    // Option 2: User passed a specific port (`proc-peek 3000`)
    if let Some(target_port) = args.port {
        let mut found_processes = Vec::new();
        for p in &ports {
            if p.port == target_port {
                found_processes.push(p.clone());
            }
        }

        if found_processes.is_empty() {
            println!("Nothing is running on port :{}.", target_port);
        } else if found_processes.len() == 1 {
            stop_process(&found_processes[0], args.yes);
        } else {
            let choice = FuzzySelect::new()
                .with_prompt("Multiple processes found on this port. Pick one")
                .items(&found_processes)
                .default(0)
                .interact_opt()
                .unwrap_or(None);

            if let Some(index) = choice {
                stop_process(&found_processes[index], args.yes);
            }
        }
        return;
    }

    // Option 3: Default interactive menu (`proc-peek`)
    let choice = FuzzySelect::new()
        .with_prompt("Select a process to kill (type to search, Esc to exit)")
        .items(&ports)
        .default(0)
        .interact_opt()
        .unwrap_or(None);

    if let Some(index) = choice {
        stop_process(&ports[index], args.yes);
    }
}