# Epholang 0.3.1

This patch updates CLI help and diagnostics. Programs written for 0.3.0 use the same syntax, static checks, runtime and EphoFMT rules in 0.3.1. The release continues the Beta prerelease channel.

## Command line

- Run `epholang` or `epholang --help` to list the commands and global options on stdout. Both exit with status 0.
- Run `epholang --version` to print `Epholang v0.3.1`.
- Unknown commands print their name and a help hint on stderr. A recognized command with incorrect arguments prints its usage. Both errors exit with status 1 before opening a source file.

## Pick a download

All binaries are packaged as archives. Choose the architecture that matches your operating system.

| System | x86-64 | ARM64 |
| --- | --- | --- |
| Windows | `epholang-0.3.1-x86_64-pc-windows-msvc.zip` | `epholang-0.3.1-aarch64-pc-windows-msvc.zip` |
| macOS | `epholang-0.3.1-x86_64-apple-darwin.tar.gz` (Intel) | `epholang-0.3.1-aarch64-apple-darwin.tar.gz` (Apple Silicon) |
| Linux with glibc | `epholang-0.3.1-x86_64-unknown-linux-gnu.tar.gz` | `epholang-0.3.1-aarch64-unknown-linux-gnu.tar.gz` |
| Linux with static musl | `epholang-0.3.1-x86_64-unknown-linux-musl.tar.gz` | `epholang-0.3.1-aarch64-unknown-linux-musl.tar.gz` |

Use glibc for distributions such as Debian, Ubuntu and Fedora, and musl for Alpine. Compare the downloaded archive's SHA-256 digest with `SHA256SUMS`. Extract it and run `epholang check program.epho` from a shell. The Windows executable is `epholang.exe`. The [installation guide](https://github.com/ItsMeQuote/epholang/wiki/Installation) includes platform-specific commands.

Install `epholang-language-0.3.1.vsix` with **Extensions → Install from VSIX** or `code --install-extension epholang-language-0.3.1.vsix`. Configure `epholang.executablePath` if the CLI is outside PATH.
