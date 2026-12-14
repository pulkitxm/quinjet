<p align="center">
  <img src="assets/quinjet-mark-240.png" width="88" height="88" alt="">
</p>

# Quinjet

[![CI](https://github.com/pulkitxm/quinjet/actions/workflows/ci.yml/badge.svg)](https://github.com/pulkitxm/quinjet/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/quinjet.svg)](https://crates.io/crates/quinjet)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A fast, live, keyboard-first Git source-control interface for the terminal, written in Rust!

<p align="center">
  <img src="assets/screenshot-changes.png" alt="The Quinjet Changes view: staged and unstaged file groups beside a side-by-side syntax-highlighted diff">
</p>

Quinjet discovers the containing Git repository from any nested directory, watches it for changes, and combines a VS Code-inspired changes list with syntax-highlighted diffs and commit history. Navigation and rendering remain independent from Git subprocess latency.

- Live changes, staging, syntax-highlighted unified and side-by-side diffs, history, branches, and stashes
- Pull requests by number: the whole conversation, every changed file, and check logs that tail while CI runs
- Every Git and GitHub action is also a subcommand with `--json` and `--watch`
- AI agents can drive it through `quinjet mcp install`, and Claude writes commit messages and reviews inside it
- Drives your own Git, so your config, credentials, SSH keys, hooks, and editor work as they are

## Install

| Platform | Command |
| --- | --- |
| macOS, Linux | `brew install pulkitxm/tap/quinjet` |
| macOS, Linux | `curl -LsSf https://quinjet.pulkit.page/install.sh \| sh` |
| Ubuntu | `sudo add-apt-repository ppa:pulkitxm/quinjet && sudo apt install quinjet` |
| Linux | `sudo snap install quinjet --classic` |
| Arch Linux | `yay -S quinjet-bin` |
| Windows | `winget install Pulkitxm.Quinjet` |
| Windows | `choco install quinjet` |
| Windows | `scoop bucket add pulkitxm https://github.com/pulkitxm/scoop-bucket; scoop install quinjet` |
| Windows | `powershell -c "irm https://quinjet.pulkit.page/install.ps1 \| iex"` |
| Node | `npm i -g @pulkitxm/quinjet` (or `bun`, `pnpm`, `yarn`) |
| Python | `uvx quinjet`, `uv tool install quinjet`, or `pipx install quinjet` |
| Rust | `cargo binstall quinjet` or `cargo install quinjet --locked` |
| Nix | `nix profile install github:pulkitxm/quinjet` |
| mise | `mise use -g github:pulkitxm/quinjet` |
| Docker | `docker run --rm -it -v "$PWD:/repo" pulkitxm/quinjet` |

<details>
<summary>Debian, Fedora, RHEL, openSUSE, and Alpine repositories</summary>

Debian and Ubuntu:

```bash
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://quinjet.pulkit.page/apt/quinjet.asc | sudo tee /etc/apt/keyrings/quinjet.asc >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/quinjet.asc] https://quinjet.pulkit.page/apt stable main" | sudo tee /etc/apt/sources.list.d/quinjet.list >/dev/null
sudo apt update && sudo apt install quinjet
```

Fedora, RHEL, Rocky, Alma, and Amazon Linux:

```bash
sudo curl -fsSLo /etc/yum.repos.d/quinjet.repo https://quinjet.pulkit.page/rpm/quinjet.repo
sudo dnf install quinjet
```

openSUSE:

```bash
sudo zypper addrepo https://quinjet.pulkit.page/rpm/quinjet.repo
sudo zypper install quinjet
```

Alpine, as root:

```bash
wget -qO /etc/apk/keys/quinjet.rsa.pub https://quinjet.pulkit.page/apk/quinjet.rsa.pub
echo https://quinjet.pulkit.page/apk >> /etc/apk/repositories
apk add quinjet
```

</details>

Git is required. A true-color terminal and a [Nerd Font](https://www.nerdfonts.com/)
are recommended, and pull requests need the [GitHub CLI](https://cli.github.com/).
`quinjet update` updates through whichever route you used. The
[installation guide](docs/guides/installation.md) covers every route in depth.

## Use

Run it anywhere inside a Git repository, or use the `q` shortcut:

```bash
quinjet
```

Press `?` for every shortcut and `:` for the command palette. `1`, `2`, and `3`
switch between Changes, History, and Pull Requests.

The same operations work from scripts:

```bash
quinjet status --json
quinjet log -n 10
quinjet pr checks 12 --watch
```

## Docs

- [Using Quinjet](docs/guides/usage.md): views, keyboard, pull requests, and accounts
- [Command-line reference](docs/cli/README.md): every subcommand and its exit codes
- [Installation](docs/guides/installation.md): every package manager, updates, and completions
- [Graftcode and AI agents](docs/guides/graftcode.md)
- [Performance and safety](docs/guides/performance-and-safety.md) and the [optimization reference](docs/optimization/techniques.md)
- [Architecture](ARCHITECTURE.md)

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) first. Quinjet is available under the
[MIT License](LICENSE).
