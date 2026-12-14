# wutils

A collection of small command-line utilities for Windows, shipped as a single `wutils.exe`.

## Usage

```
wutils <COMMAND> [ARGS...]
```

| Command | Description |
| --- | --- |
| `base64` | Encode/decode Base64 |
| `sha256sum` | Compute SHA256 hash of files or stdin |
| `touch` | Create a file or update file timestamps |
| `time` | Measure command execution time |
| `which` | Locate a command in PATH |

```powershell
wutils base64 -e "hello"
wutils sha256sum file.txt
wutils time cargo build
```

`wutils --help` lists every command, and `wutils <COMMAND> --help` shows the options for a single one.

### Standalone names

The binary also dispatches on the name it was invoked by, so a copy or hardlink
named after a tool works without the `wutils` prefix:

```powershell
New-Item -ItemType HardLink -Path base64.exe -Target wutils.exe
.\base64 -e "hello"
```

## Install

### Scoop (recommended)

Add my scoop bucket
```powershell
scoop bucket add nikirack https://github.com/nikirack/bucket
```

Install the program
```
scoop install nikirack/wutils
```

### Manual

Download [`wutils.exe`](https://github.com/nikirack/wutils/releases/latest/download/wutils.exe) and put it in a folder on your `PATH`.

## Build

```powershell
cargo build --release
```

This produces a single `target/release/wutils.exe`.
