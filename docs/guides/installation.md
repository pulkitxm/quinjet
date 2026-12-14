# Installation

Every route installs the same static release binary, or builds it from the same
source, and gives you the `quinjet` command with its `q` shortcut.

Git is required at runtime. A terminal with true-color support and a current
[Nerd Font](https://www.nerdfonts.com/) is recommended; the patched font
renders the [file icons](../file-icons.md), and filenames stay usable without
it. The Pull Requests view also needs the [GitHub CLI](https://cli.github.com/)
signed in with `gh auth login`. Everything else works without `gh`.

## macOS and Linux

### Homebrew

```bash
brew install pulkitxm/tap/quinjet
```

The formula verifies the release checksum and installs the executable, `q`,
completions, and the manual page. See the [Homebrew guide](homebrew.md).

### Install script

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://quinjet.pulkit.page/install.sh | sh
```

The script detects the operating system and CPU, downloads the matching binary
from the latest release, verifies its SHA-256 checksum, adds the directory to
`PATH` when needed, installs completions, and adds `q`. A root installation
uses `/usr/local/bin` when it is writable and already on `PATH`, which also
suits containers. It does not need Rust.

Pass `--version` or `--bin-dir` to pick a release or a directory:

```bash
curl --proto '=https' --tlsv1.2 -LsSf https://quinjet.pulkit.page/install.sh | sh -s -- --version vX.Y.Z
```

### Nix

```bash
nix profile install github:pulkitxm/quinjet
```

The flake builds Quinjet from source for x86-64 and ARM64 Linux and macOS, with
completions, the manual page, and `q`. `nix run github:pulkitxm/quinjet` runs
it once without installing.

### mise

```bash
mise use -g github:pulkitxm/quinjet
```

mise downloads the release binary for your platform from GitHub.

## Linux

### Ubuntu PPA

```bash
sudo add-apt-repository ppa:pulkitxm/quinjet
sudo apt install quinjet
```

Launchpad builds x86-64 and ARM64 packages for every supported Ubuntu release.
See the [PPA guide](ppa.md).

### apt

On Debian, Ubuntu, and their derivatives:

```bash
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://quinjet.pulkit.page/apt/quinjet.asc | sudo tee /etc/apt/keyrings/quinjet.asc >/dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/quinjet.asc] https://quinjet.pulkit.page/apt stable main" | sudo tee /etc/apt/sources.list.d/quinjet.list >/dev/null
sudo apt update
sudo apt install quinjet
```

See the [apt guide](apt.md).

### dnf

On Fedora, RHEL, Rocky, Alma, and Amazon Linux:

```bash
sudo curl -fsSLo /etc/yum.repos.d/quinjet.repo https://quinjet.pulkit.page/rpm/quinjet.repo
sudo dnf install quinjet
```

Upgrade with `sudo dnf upgrade quinjet`.

### zypper

On openSUSE:

```bash
sudo zypper addrepo https://quinjet.pulkit.page/rpm/quinjet.repo
sudo zypper install quinjet
```

Upgrade with `sudo zypper update quinjet`.

The dnf and zypper repository serves x86-64 and ARM64 packages. The repository
metadata and every package are signed with the same key as the apt repository,
published at `https://quinjet.pulkit.page/rpm/quinjet.asc`.

### apk

On Alpine, as root:

```bash
wget -qO /etc/apk/keys/quinjet.rsa.pub https://quinjet.pulkit.page/apk/quinjet.rsa.pub
echo https://quinjet.pulkit.page/apk >>/etc/apk/repositories
apk add quinjet
```

Upgrade with `apk upgrade quinjet`.

The apt, dnf, zypper, and apk packages install the executable at
`/usr/bin/quinjet`, `q` beside it, bash, fish, and zsh completions, and the
manual page, and depend on Git.

### Snap

```bash
sudo snap install quinjet --classic
```

Snapd keeps Quinjet up to date in the background. See the
[Snap guide](snap.md) for the `q` alias.

### Arch Linux

The community-maintained [`quinjet-bin`](https://aur.archlinux.org/packages/quinjet-bin)
AUR package installs the release binary:

```bash
yay -S quinjet-bin
```

## Windows

### Winget

```powershell
winget install --id Pulkitxm.Quinjet --exact
```

Winget also installs Git when it is missing. See the [Winget guide](winget.md).

### Chocolatey

```powershell
choco install quinjet
```

The package installs `quinjet.exe` and `q.exe` and depends on the `git`
package. Upgrade with `choco upgrade quinjet`.

### Scoop

```powershell
scoop bucket add pulkitxm https://github.com/pulkitxm/scoop-bucket
scoop install quinjet
```

Upgrade with `scoop update quinjet`.

### PowerShell script

```powershell
powershell -c "irm https://quinjet.pulkit.page/install.ps1 | iex"
```

`QUINJET_VERSION` and `QUINJET_INSTALL_DIR` select a release and a directory.

## Language package managers

### npm

```bash
npm install --global @pulkitxm/quinjet
```

The package is scoped because `quinjet` on npm belongs to an unrelated
project; the commands it installs are still `quinjet` and `q`. Each platform's
binary comes from its own optional dependency, such as
`@pulkitxm/quinjet-linux-x64`, and no build step runs.
`bun add -g @pulkitxm/quinjet`, `pnpm add -g @pulkitxm/quinjet`, and
`npx @pulkitxm/quinjet` work too.

### PyPI

```bash
uvx quinjet
uv tool install quinjet
pipx install quinjet
```

The wheels wrap the release binaries for x86-64 and ARM64 Linux (glibc and
musl), macOS, and x86-64 Windows. They contain no Python code.

### Cargo

```bash
cargo binstall quinjet
cargo install quinjet --locked
```

[cargo-binstall](https://github.com/cargo-bins/cargo-binstall) downloads the
release binary; `cargo install` builds from crates.io. Build the latest source
with `cargo install --git https://github.com/pulkitxm/quinjet --locked`.

## Container image

```bash
docker run --rm -it -v "$PWD:/repo" pulkitxm/quinjet
```

The image is also published as `ghcr.io/pulkitxm/quinjet` for x86-64 and ARM64.
It contains Git, trusts the mounted repository, and starts Quinjet in `/repo`,
so `docker run --rm -v "$PWD:/repo" pulkitxm/quinjet status` works as a
one-off command too. It runs as user 1000; add `--user "$(id -u):$(id -g)"`
when your user ID differs, so files Quinjet writes stay yours. Upgrade with
`docker pull pulkitxm/quinjet`.

## Updating

```bash
quinjet update --check
quinjet update
```

Script, Cargo, cargo-binstall, and copied-binary installations update
themselves. The updater replaces the executable that is actually running,
following `q` to the same file, pins the download to one release, verifies its
SHA-256 checksum before replacing anything, and refreshes the installed shell
completions.

Every package manager keeps its own installation. `quinjet update` runs
`brew upgrade quinjet` for Homebrew, and for every other manager it prints the
matching command and exits 4 without touching the file. `quinjet update
--check` works everywhere. See [`quinjet update`](../cli/update.md).

## Shell completions and `q`

The first run after a Cargo, cargo-binstall, npm, PyPI, Scoop, Chocolatey,
Winget, mise, AUR, or copied-binary installation detects your shell, installs
its completions, and adds a `q` launcher on `PATH`, beside the executable when
that directory is writable. Later runs refresh stale scripts without rewriting
current ones. Deleting a generated script, a marked completion block, or the
`q` launcher opts out permanently, and updates do not restore it. Homebrew,
apt, dnf, zypper, apk, Snap, Nix, and the container image ship their own
completions instead.
