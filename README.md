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
| `qr` | Generate a qr code in the terminal |

```powershell
wutils base64 -e "hello"
wutils sha256sum file.txt
wutils time cargo build
```

`wutils --help` lists every command, and `wutils <COMMAND> --help` shows the options for a single one.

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

## License

This project is licensed under the **GNU General Public License v3.0 or later (GPL-3.0-or-later)**.

You are free to use, study, modify, and redistribute this software under the terms of the license.

See the [LICENSE](LICENSE) file for the full license text.

SPDX-License-Identifier: GPL-3.0-or-later

Copyright (C) 2026 Nikirack