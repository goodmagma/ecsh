# Ecsh

[![Latest release](https://img.shields.io/github/v/release/goodmagma/ecsh?label=latest%20release)](https://github.com/goodmagma/ecsh/releases/latest)
[![Release](https://img.shields.io/github/release-date/goodmagma/ecsh?label=release)](https://github.com/goodmagma/ecsh/releases)
[![build](https://github.com/goodmagma/ecsh/actions/workflows/release.yml/badge.svg)](https://github.com/goodmagma/ecsh/actions/workflows/release.yml)
[![Downloads](https://img.shields.io/github/downloads/goodmagma/ecsh/total?label=downloads)](https://github.com/goodmagma/ecsh/releases)
[![Platforms](https://img.shields.io/badge/platforms-linux%20%7C%20macos%20%7C%20windows-blue)](#install)
[![Built with](https://img.shields.io/badge/built%20with-Rust-orange?logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

AWS ECS Shell helper.

`ecsh` automates connecting an interactive shell to a running ECS task. It lists
the services of a cluster, then the running tasks, and opens a shell into the one
you pick — via `aws ecs execute-command` — without you having to remember ARNs or
long command lines.

![ecsh demo: pick a profile, a service and a task with the arrow keys](docs/demo.svg)

## Getting started

To make it work, first install the AWS CLI and the Session Manager plugin for your
operating system.

### Install AWS CLI

- [Install or update the latest version of the AWS CLI](https://docs.aws.amazon.com/cli/latest/userguide/getting-started-install.html)

### Install Session Manager Plugin

- [Install the Session Manager plugin for the AWS CLI](https://docs.aws.amazon.com/systems-manager/latest/userguide/session-manager-working-with-install-plugin.html)

### Configure AWS CLI

```bash
aws --version
aws configure
```

Configure a second AWS profile (optional):

```bash
aws configure --profile prod
```

## Install

`ecsh` is a single self-contained executable: no Java or other runtime needed.

Download the archive for your platform from the
[Releases page](https://github.com/goodmagma/ecsh/releases):

| Platform              | Archive                       |
|-----------------------|-------------------------------|
| Linux x86_64          | `ecsh-linux-x86_64.tar.gz`    |
| Linux ARM64           | `ecsh-linux-arm64.tar.gz`     |
| macOS Intel           | `ecsh-macos-x86_64.tar.gz`    |
| macOS Apple Silicon   | `ecsh-macos-arm64.tar.gz`     |
| Windows x86_64        | `ecsh-windows-x86_64.zip`     |
| Windows ARM64         | `ecsh-windows-arm64.zip`      |

Extract it and copy `ecsh` (`ecsh.exe` on Windows) into a folder on your `PATH`.
You can then call `ecsh` from anywhere.

On macOS, a binary downloaded from the browser is quarantined; clear the flag once:

```bash
xattr -d com.apple.quarantine ./ecsh
```

## Build from source

Requires [Rust](https://rustup.rs/).

```bash
cargo build --release
```

The executable is written to `target/release/ecsh` (`ecsh.exe` on Windows).

## Release

The GitHub Actions workflow in `.github/workflows/release.yml` tests and builds
binaries for Linux, macOS and Windows (x86_64 and ARM64) on every push. Pushing a
version tag also publishes a GitHub Release with the archives and `SHA256SUMS.txt`:

```bash
git tag v0.1.0
git push origin v0.1.0
```

Keep the tag in sync with `version` in `Cargo.toml`.

## Usage

```
Usage: ecsh [--options] [profile]
Run with no arguments to pick a profile from a menu.
Where options are:
    --help:       This help
    --configure:  Configure wizard
    --list:       List saved profiles
```

### Options

| Command              | Description                                                                 |
|----------------------|-----------------------------------------------------------------------------|
| `ecsh`               | Show a menu of saved profiles; pick one with the arrow keys to connect.    |
| `ecsh <profile>`     | Connect directly using the named profile (e.g. `ecsh prod`).               |
| `ecsh --configure`   | Run the configuration wizard to create/update a profile.                    |
| `ecsh --list`        | Print the saved profiles (display only, no selection).                     |
| `ecsh --help`        | Show usage help.                                                            |

Profiles are stored in `~/.ecsh` (on Windows `C:\Users\<you>\.ecsh`), one
`cluster` entry per profile. The file format is unchanged from the old Java
version, so existing profiles keep working.

### Menus

Every choice (profile, service, task) is an arrow-key menu:

| Key          | Action              |
|--------------|---------------------|
| `↑` / `↓`    | Move the selector   |
| `Enter`      | Confirm             |
| `Esc` / `q`  | Cancel and exit     |

Long lists scroll, showing 15 entries at a time.

### Configure ECSH and profiles

```bash
ecsh --configure

AWS ECS Shell - v0.1.0

Loading configuration file C:\Users\Denis\.ecsh
✔ Profile name · dev
✔ Cluster name · dev-mycluster
Saving Configuration file C:\Users\Denis\.ecsh
```

`ecsh` lets you define several profiles. Enter a profile name during
configuration (e.g. `prod`); each profile maps to one cluster.

### Select a profile (default, no arguments)

Running `ecsh` with no arguments shows the saved profiles, together with their
cluster, and lets you pick one with the arrow keys to start it immediately:

```bash
ecsh

AWS ECS Shell - v0.1.0

Loading configuration file C:\Users\Denis\.ecsh
? Select Profile ›
  dev -> dev-mycluster
❯ prod -> prod-mycluster
```

To skip the menu and connect straight to a known profile, pass its name:

```bash
ecsh prod
```

### List profiles

`--list` prints the saved profiles and their clusters without prompting for a
selection:

```bash
ecsh --list

AWS ECS Shell - v0.1.0

Loading configuration file C:\Users\Denis\.ecsh
Saved profiles in C:\Users\Denis\.ecsh:
    dev -> dev-mycluster
    prod -> prod-mycluster
```

### Connecting to a task

Once a profile is selected, `ecsh` walks you through the connection:

```bash
ecsh prod

Connect to Cluster: prod-mycluster
✔ Select Service · service-api
Task: 1a2b3c4d5e6f7g8h
Launching shell...
```

If a service has more than one running task, `ecsh` asks which task to connect to;
with a single task it connects automatically. The shell opens in a new terminal
window: `start` on Windows, Terminal.app on macOS, `xterm` on Linux.
