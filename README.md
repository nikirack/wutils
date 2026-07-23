# wutils

A collection of Unix-style CLI utilities for Windows

## Tools

base64: Encode/decode Base64
sha256sum: Compute SHA256 hash of files or stdin
touch: Create a file or update file timestamps
time: Measure command execution time
which: Locate a command in PATH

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

Download the latest `.zip` from [Releases](https://github.com/nikirack/wutils/releases), extract, and add the folder to your `PATH`.

## Build

```powershell
cargo build --release
```
