
# proc-peek

A fast, cross-platform CLI to inspect and kill processes listening on local TCP ports—showing **port**, **process name**, **PID**, **RAM usage**, and **working directory** in one interactive fuzzy-searchable list.


https://github.com/user-attachments/assets/833b4d06-7488-4de5-a1f1-825354d967d8


No more remembering `lsof -i :3000` on macOS/Linux or `netstat -ano` + `taskkill` on Windows.
Why `proc-peek`?
When running multiple local servers (`node`, `python`, `cargo`, `vite`), standard port tools only show a generic process name and PID. `proc-peek` displays the project folder name (`dir`) alongside each port so you know which service you are terminating.
```text
? Select a process to kill (type to search, Esc to exit) ›
❯ :3000  | node             | PID 41820   |  114 MB | dir: web-frontend
  :5432  | postgres         | PID 1104    |   42 MB | dir: -
  :8000  | python3          | PID 41905   |   68 MB | dir: ml-api
```
Installation
From Source (Cargo)
```bash
git clone https://github.com/Dhakshin2007/proc_peek.git
cd <file_name>(proc_peek/proc-peek)
cargo install --path .
```
Usage
1. Interactive Search Menu (Default)
Run `proc-peek` with no arguments, type to filter by port, process name, or folder, and press `Enter` to terminate:
```bash
proc-peek
```
2. Target a Specific Port
Kill whatever is occupying port `3000`:
```bash
proc-peek 3000
```
Skip the confirmation prompt with `-y`:
```bash
proc-peek 3000 -y
```
3. List Open Ports (Non-Interactive)
Print a clean snapshot of all active TCP listeners:
```bash
proc-peek --list
```
CLI Flags
Flag	Description
`[PORT]`	Target a specific port directly (e.g. `proc-peek 8080`)
`-l, --list`	Print active ports and exit without interactive selection
`-y, --yes`	Skip confirmation prompt before terminating the process
`-h, --help`	Print help information
`-V, --version`	Print version information
Built With
`listeners` — Cross-platform TCP socket-to-PID discovery
`sysinfo` — Process memory, working directory (`cwd`), and termination
`dialoguer` — Interactive terminal fuzzy search & prompts
`clap` — Command-line argument parsing
License
MIT
