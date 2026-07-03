# Ecsh

AWS ECS Shell helper.

`ecsh` automates connecting an interactive shell to a running ECS task. It lists
the services of a cluster, then the running tasks, and opens a shell into the one
you pick — via `aws ecs execute-command` — without you having to remember ARNs or
long command lines.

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

## Compile and install

```bash
javac Ecsh.java
```

Copy `ecsh.bat` (Windows), `ecsh.sh` (Linux/macOS) and `Ecsh.class` into a folder
that is on your system `PATH`. You can then call `ecsh` from anywhere.

## Usage

```
Usage: ecsh [--options] [profile]
Where options are:
    --help:       This help
    --configure:  Configure wizard
    --list:       List saved profiles
```

### Options

| Command              | Description                                                                 |
|----------------------|-----------------------------------------------------------------------------|
| `ecsh`               | Connect using the `default` profile.                                        |
| `ecsh <profile>`     | Connect using the named profile (e.g. `ecsh prod`).                         |
| `ecsh --configure`   | Run the configuration wizard to create/update a profile.                    |
| `ecsh --list`        | Show a numbered list of saved profiles; pick one to connect.               |
| `ecsh --help`        | Show usage help.                                                            |

Profiles are stored in `~/.ecsh` (on Windows `C:\Users\<you>\.ecsh`), one
`cluster` entry per profile.

### Configure ECSH and profiles

```bash
ecsh --configure

AWS ECS Shell - v1.4.0

Loading configuration file C:\Users\Denis\.ecsh
Profile name[default]:
Cluster name: dev-mycluster
Saving Configuration file C:\Users\Denis\.ecsh
```

`ecsh` lets you define several profiles. The `default` profile is the one loaded
when you run `ecsh` with no arguments.

To define another profile, enter a profile name during configuration (e.g. `prod`)
and then run:

```bash
ecsh prod
```

### List and select a profile

`--list` prints the saved profiles numbered, together with their cluster, and lets
you pick one by number to start it immediately:

```bash
ecsh --list

AWS ECS Shell - v1.4.0

Loading configuration file C:\Users\Denis\.ecsh
Saved profiles in C:\Users\Denis\.ecsh:
1) default -> dev-mycluster
2) prod -> prod-mycluster
Select Profile (1-2): 2
```

### Connecting to a task

Once a profile is selected, `ecsh` walks you through the connection:

```bash
ecsh prod

Connect to Cluster: prod-mycluster
1) service-api
2) service-worker
Select Service (1-2): 1
1) 1a2b3c4d5e6f7g8h
Launching shell...
```

If a service has more than one running task, `ecsh` asks which task to connect to;
with a single task it connects automatically. The shell opens in a new terminal
window (`start` on Windows, `xterm` on Linux/macOS).
