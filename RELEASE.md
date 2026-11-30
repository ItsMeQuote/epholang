# Epholang 0.3.2

Windows x64 and ARM64 builds now include Version Information. Open the properties of the extracted `epholang.exe` and select **Details** to see the file description, product name, copyright and version. Both version fields come from the Cargo package version. Run `epholang --version` on any platform to print `Epholang v0.3.2`.

The language, CLI commands and formatter remain compatible with 0.3.1.

## Pick a download

All binaries are packaged as archives. Choose the architecture that matches your operating system.

| System | x86-64 | ARM64 |
| --- | --- | --- |
| Windows | `epholang-0.3.2-x86_64-pc-windows-msvc.zip` | `epholang-0.3.2-aarch64-pc-windows-msvc.zip` |
| macOS | `epholang-0.3.2-x86_64-apple-darwin.tar.gz` (Intel) | `epholang-0.3.2-aarch64-apple-darwin.tar.gz` (Apple Silicon) |
| Linux with glibc | `epholang-0.3.2-x86_64-unknown-linux-gnu.tar.gz` | `epholang-0.3.2-aarch64-unknown-linux-gnu.tar.gz` |
| Linux with static musl | `epholang-0.3.2-x86_64-unknown-linux-musl.tar.gz` | `epholang-0.3.2-aarch64-unknown-linux-musl.tar.gz` |

Use glibc for distributions such as Debian, Ubuntu and Fedora, and musl for Alpine. Compare the downloaded archive's SHA-256 digest with `SHA256SUMS`. Extract it and run `epholang check program.epho` from a shell. The Windows executable is `epholang.exe`. The [installation guide](https://github.com/ItsMeQuote/epholang/wiki/Installation) includes platform-specific commands.

Install `epholang-language-0.3.2.vsix` with **Extensions → Install from VSIX** or `code --install-extension epholang-language-0.3.2.vsix`. Configure `epholang.executablePath` if the CLI is outside PATH.
