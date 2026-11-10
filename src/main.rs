//! AWS ECS Shell: automate opening an interactive shell on an ECS task.
//!
//! Requires the AWS CLI and the Session Manager plugin on the PATH.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::process::{self, Command, Stdio};

use dialoguer::theme::ColorfulTheme;
use dialoguer::{Input, Select};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_SHELL: &str = "/bin/sh";
const CLUSTER_SUFFIX: &str = ".cluster";
/// Rows shown at once in a selection menu; longer lists scroll.
const MENU_HEIGHT: usize = 15;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Profiles saved in `~/.ecsh`, in Java `Properties` format
/// (`<profile>.cluster=<cluster>`), kept compatible with ecsh 1.x.
struct Config {
    path: PathBuf,
    entries: BTreeMap<String, String>,
}

impl Config {
    fn load() -> Config {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let path = home.join(".ecsh");

        let entries = match fs::read_to_string(&path) {
            Ok(text) => {
                println!("Loading configuration file {}", path.display());
                parse_properties(&text)
            }
            // Missing/unreadable config: treated as empty configuration
            Err(_) => BTreeMap::new(),
        };

        Config { path, entries }
    }

    fn cluster(&self, profile: &str) -> Option<&String> {
        self.entries.get(&format!("{profile}{CLUSTER_SUFFIX}"))
    }

    /// Profile names (keys ending in `.cluster`), sorted.
    fn profiles(&self) -> Vec<&str> {
        self.entries
            .keys()
            .filter_map(|key| key.strip_suffix(CLUSTER_SUFFIX))
            .collect()
    }

    fn store(&mut self, profile: &str, cluster: &str) {
        self.entries
            .insert(format!("{profile}{CLUSTER_SUFFIX}"), cluster.to_string());

        match fs::write(&self.path, format_properties(&self.entries)) {
            Ok(()) => println!("Saving Configuration file {}", self.path.display()),
            Err(e) => eprintln!(
                "Cannot save configuration file {}: {e}",
                self.path.display()
            ),
        }
    }
}

fn main() {
    // A Ctrl+C inside a menu would otherwise leave the cursor hidden.
    let _ = ctrlc::set_handler(|| {
        restore_terminal();
        process::exit(130);
    });

    println!("AWS ECS Shell - v{VERSION}");
    println!();

    let mut config = Config::load();
    let arg = std::env::args().nth(1);

    let result = match arg.as_deref() {
        Some("--help") => {
            print_help();
            Ok(())
        }
        Some("--configure") => handle_configure(&mut config),
        Some("--list") => {
            handle_list(&config);
            Ok(())
        }
        // Explicit profile: connect directly
        Some(profile) => match config.cluster(profile) {
            Some(cluster) => connect(profile, cluster),
            None => {
                println!("No profile with name '{profile}' found. Exit.");
                process::exit(1);
            }
        },
        // No arguments: show the interactive profile menu
        None => handle_select(&config),
    };

    if let Err(e) = result {
        restore_terminal();
        eprintln!("Error: {e}");
        process::exit(1);
    }
}

fn restore_terminal() {
    let _ = console::Term::stdout().show_cursor();
    let _ = console::Term::stderr().show_cursor();
}

fn print_help() {
    println!("Usage: ecsh [--options] [profile]");
    println!("Run with no arguments to pick a profile from a menu.");
    println!("Where options are:");
    println!("    --help:       This help");
    println!("    --configure:  Configure wizard");
    println!("    --list:       List saved profiles");
    println!();
}

/// Show the saved profiles (display only, no selection).
fn handle_list(config: &Config) {
    let profiles = config.profiles();

    if profiles.is_empty() {
        println!("No profiles saved in {}", config.path.display());
        return;
    }

    println!("Saved profiles in {}:", config.path.display());
    for name in profiles {
        let cluster = config.cluster(name).map_or("", String::as_str);
        println!("    {name} -> {cluster}");
    }
}

/// Let the user pick a saved profile from a menu and connect with it.
/// This is the default action when ecsh is run with no arguments.
fn handle_select(config: &Config) -> Result<()> {
    let profiles = config.profiles();

    if profiles.is_empty() {
        println!(
            "No profiles saved in {}. Run 'ecsh --configure' first.",
            config.path.display()
        );
        return Ok(());
    }

    let labels: Vec<String> = profiles
        .iter()
        .map(|name| {
            let cluster = config.cluster(name).map_or("", String::as_str);
            format!("{name} -> {cluster}")
        })
        .collect();

    let idx = choose("Select Profile", &labels)?;
    let profile = profiles[idx];
    let cluster = config.cluster(profile).map_or("", String::as_str);

    connect(profile, cluster)
}

fn handle_configure(config: &mut Config) -> Result<()> {
    let profile = read_text("Profile name")?;
    let cluster = read_text("Cluster name")?;

    config.store(&profile, &cluster);

    Ok(())
}

/// Pick a service, then a task, then open a shell on it.
fn connect(profile: &str, cluster: &str) -> Result<()> {
    println!("Connect to Cluster: {cluster}");

    let services = list_resources(&[
        "ecs", "list-services", "--output", "text",
        "--profile", profile, "--cluster", cluster,
    ])?;

    if services.is_empty() {
        println!("No service found, exit.");
        return Ok(());
    }

    let service = &services[choose("Select Service", &services)?];

    let tasks = list_resources(&[
        "ecs", "list-tasks", "--output", "text",
        "--profile", profile, "--cluster", cluster, "--service-name", service,
    ])?;

    let task = match tasks.len() {
        0 => {
            println!("No task running, exit.");
            return Ok(());
        }
        1 => {
            println!("Task: {}", tasks[0]);
            &tasks[0]
        }
        _ => &tasks[choose("Select Task", &tasks)?],
    };

    launch_shell(profile, cluster, task)
}

/// Arrow-key menu (Up/Down to move, Enter to confirm, Esc or q to quit).
/// Returns the index of the chosen item.
fn choose<T: std::fmt::Display>(prompt: &str, items: &[T]) -> Result<usize> {
    let choice = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .items(items)
        .default(0)
        .max_length(MENU_HEIGHT)
        .interact_opt()?;

    match choice {
        Some(idx) => Ok(idx),
        None => {
            println!("Cancelled.");
            process::exit(0);
        }
    }
}

fn read_text(prompt: &str) -> Result<String> {
    let text: String = Input::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .interact_text()?;

    Ok(text.trim().to_string())
}

/// `aws` launcher. On Windows go through cmd.exe so both `aws.exe`
/// (CLI v2) and `aws.cmd` (pip-installed CLI v1) are found.
fn aws_command() -> Command {
    if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/C", "aws"]);
        cmd
    } else {
        Command::new("aws")
    }
}

/// Run an `aws ecs list-*` command and return the sorted, non-empty
/// resource names extracted from each output line.
fn list_resources(args: &[&str]) -> Result<Vec<String>> {
    println!("Running command:\naws {}", args.join(" "));

    let output = aws_command()
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(aws_error)?;

    if !output.status.success() {
        return Err(format!("aws command failed ({})", output.status).into());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut resources: Vec<String> = stdout
        .lines()
        .map(|line| arn_resource(line).trim().to_string())
        .filter(|resource| !resource.is_empty())
        .collect();

    resources.sort();

    Ok(resources)
}

fn aws_error(e: io::Error) -> Box<dyn Error> {
    if e.kind() == io::ErrorKind::NotFound {
        "aws CLI not found in PATH".into()
    } else {
        e.into()
    }
}

/// Resource part of an ARN: everything after the last `/`.
fn arn_resource(arn: &str) -> &str {
    arn.rsplit('/').next().unwrap_or(arn)
}

/// Open `aws ecs execute-command` in a new terminal window.
fn launch_shell(profile: &str, cluster: &str, task: &str) -> Result<()> {
    let aws_args = [
        "ecs", "execute-command", "--profile", profile, "--cluster", cluster,
        "--task", task, "--interactive", "--command", DEFAULT_SHELL,
    ];
    let shell_line = std::iter::once("aws")
        .chain(aws_args)
        .map(sh_quote)
        .collect::<Vec<_>>()
        .join(" ");

    println!("Running command:\n{shell_line}");

    if cfg!(windows) {
        // `start ""`: empty window title, so the first real arg is not eaten as title
        Command::new("cmd")
            .args(["/C", "start", "", "aws"])
            .args(aws_args)
            .status()?;
    } else if cfg!(target_os = "macos") {
        let script = format!(
            "tell application \"Terminal\" to do script \"{}\"",
            applescript_escape(&shell_line)
        );
        Command::new("osascript")
            .args(["-e", &script, "-e", "tell application \"Terminal\" to activate"])
            .status()?;
    } else {
        // xterm keeps running after ecsh exits
        Command::new("xterm")
            .arg("-e")
            .arg("aws")
            .args(aws_args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| -> Box<dyn Error> {
                if e.kind() == io::ErrorKind::NotFound {
                    "xterm not found in PATH".into()
                } else {
                    e.into()
                }
            })?;
    }

    println!("Launching shell...");

    Ok(())
}

/// Quote an argument for a POSIX shell when it contains special characters.
fn sh_quote(arg: &str) -> String {
    let safe = !arg.is_empty()
        && arg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-./:=@,+".contains(c));

    if safe {
        arg.to_string()
    } else {
        format!("'{}'", arg.replace('\'', r"'\''"))
    }
}

fn applescript_escape(text: &str) -> String {
    text.replace('\\', r"\\").replace('"', "\\\"")
}

// ---------------------------------------------------------------------------
// Java `Properties` format, so ~/.ecsh written by ecsh 1.x keeps working.
// ---------------------------------------------------------------------------

fn parse_properties(text: &str) -> BTreeMap<String, String> {
    let is_blank = |c: char| matches!(c, ' ' | '\t' | '\x0c');
    let mut entries = BTreeMap::new();

    for line in text.lines() {
        let line = line.trim_start_matches(is_blank);
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }

        // Key ends at the first unescaped '=', ':' or blank
        let mut escaped = false;
        let mut key_end = line.len();
        for (i, c) in line.char_indices() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '=' || c == ':' || is_blank(c) {
                key_end = i;
                break;
            }
        }

        let mut value = line[key_end..].trim_start_matches(is_blank);
        if let Some(rest) = value.strip_prefix(|c| c == '=' || c == ':') {
            value = rest.trim_start_matches(is_blank);
        }

        entries.insert(unescape(&line[..key_end]), unescape(value));
    }

    entries
}

fn format_properties(entries: &BTreeMap<String, String>) -> String {
    let mut out = String::from("#ecsh configuration\n");
    for (key, value) in entries {
        out.push_str(&escape(key, true));
        out.push('=');
        out.push_str(&escape(value, false));
        out.push('\n');
    }
    out
}

fn unescape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();

    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('f') => out.push('\x0c'),
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                    out.push(ch);
                }
            }
            Some(other) => out.push(other),
            None => {}
        }
    }

    out
}

fn escape(text: &str, is_key: bool) -> String {
    let mut out = String::with_capacity(text.len());

    for (i, c) in text.chars().enumerate() {
        match c {
            ' ' if is_key || i == 0 => out.push_str(r"\ "),
            '\\' => out.push_str(r"\\"),
            '\t' => out.push_str(r"\t"),
            '\n' => out.push_str(r"\n"),
            '\r' => out.push_str(r"\r"),
            '\x0c' => out.push_str(r"\f"),
            '=' | ':' | '#' | '!' => {
                out.push('\\');
                out.push(c);
            }
            c if !(' '..='~').contains(&c) => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{unit:04X}"));
                }
            }
            c => out.push(c),
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_java_properties_file() {
        let text = "#Mon Jul 06 11:34:00 CEST 2026\r\n\
                    dev.cluster=dev-mycluster\r\n\
                    prod.cluster = prod\\:cluster\r\n\
                    \r\n\
                    ! comment\n";
        let entries = parse_properties(text);

        assert_eq!(entries.get("dev.cluster").unwrap(), "dev-mycluster");
        assert_eq!(entries.get("prod.cluster").unwrap(), "prod:cluster");
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn round_trips_special_characters() {
        let mut entries = BTreeMap::new();
        entries.insert("my profile.cluster".to_string(), " a=b:c#d\\é".to_string());

        assert_eq!(parse_properties(&format_properties(&entries)), entries);
    }

    #[test]
    fn extracts_arn_resource() {
        assert_eq!(
            arn_resource("SERVICEARNS\tarn:aws:ecs:eu-west-1:123:service/my-cluster/api"),
            "api"
        );
        assert_eq!(arn_resource("plain"), "plain");
    }

    #[test]
    fn quotes_shell_arguments() {
        assert_eq!(sh_quote("/bin/sh"), "/bin/sh");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
    }
}
