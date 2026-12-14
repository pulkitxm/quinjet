use std::path::Path;
use std::process::Command;

use super::PROGRAM;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Manager {
    pub kind: ManagerKind,
    pub name: &'static str,
    pub upgrade: &'static str,
    pub owns_integrations: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ManagerKind {
    Apk,
    Apt,
    Aur,
    Chocolatey,
    Container,
    Homebrew,
    Mise,
    Nix,
    Npm,
    Pip,
    Pipx,
    Rpm,
    Scoop,
    Snap,
    Uv,
    Winget,
}

const APK: Manager = Manager {
    kind: ManagerKind::Apk,
    name: "apk",
    upgrade: "apk upgrade quinjet",
    owns_integrations: true,
};
const APT: Manager = Manager {
    kind: ManagerKind::Apt,
    name: "apt",
    upgrade: "sudo apt update && sudo apt install --only-upgrade quinjet",
    owns_integrations: true,
};
const AUR: Manager = Manager {
    kind: ManagerKind::Aur,
    name: "pacman",
    upgrade: "yay -Syu quinjet-bin",
    owns_integrations: false,
};
const CHOCOLATEY: Manager = Manager {
    kind: ManagerKind::Chocolatey,
    name: "Chocolatey",
    upgrade: "choco upgrade quinjet",
    owns_integrations: false,
};
const CONTAINER: Manager = Manager {
    kind: ManagerKind::Container,
    name: "The container image",
    upgrade: "docker pull pulkitxm/quinjet",
    owns_integrations: true,
};
const DNF: Manager = Manager {
    kind: ManagerKind::Rpm,
    name: "dnf",
    upgrade: "sudo dnf upgrade quinjet",
    owns_integrations: true,
};
const HOMEBREW: Manager = Manager {
    kind: ManagerKind::Homebrew,
    name: "Homebrew",
    upgrade: "brew upgrade quinjet",
    owns_integrations: true,
};
const MISE: Manager = Manager {
    kind: ManagerKind::Mise,
    name: "mise",
    upgrade: "mise upgrade github:pulkitxm/quinjet",
    owns_integrations: false,
};
const NIX: Manager = Manager {
    kind: ManagerKind::Nix,
    name: "Nix",
    upgrade: "nix profile upgrade quinjet",
    owns_integrations: true,
};
const NPM: Manager = Manager {
    kind: ManagerKind::Npm,
    name: "npm",
    upgrade: "npm install --global @pulkitxm/quinjet@latest",
    owns_integrations: false,
};
const PIP: Manager = Manager {
    kind: ManagerKind::Pip,
    name: "pip",
    upgrade: "pip install --upgrade quinjet",
    owns_integrations: false,
};
const PIPX: Manager = Manager {
    kind: ManagerKind::Pipx,
    name: "pipx",
    upgrade: "pipx upgrade quinjet",
    owns_integrations: false,
};
const SCOOP: Manager = Manager {
    kind: ManagerKind::Scoop,
    name: "Scoop",
    upgrade: "scoop update quinjet",
    owns_integrations: false,
};
const SNAP: Manager = Manager {
    kind: ManagerKind::Snap,
    name: "Snap",
    upgrade: "sudo snap refresh quinjet",
    owns_integrations: true,
};
const UV_TOOL: Manager = Manager {
    kind: ManagerKind::Uv,
    name: "uv",
    upgrade: "uv tool upgrade quinjet",
    owns_integrations: false,
};
const UVX: Manager = Manager {
    kind: ManagerKind::Uv,
    name: "uvx",
    upgrade: "uvx quinjet@latest",
    owns_integrations: false,
};
const WINGET: Manager = Manager {
    kind: ManagerKind::Winget,
    name: "Winget",
    upgrade: "winget upgrade Pulkitxm.Quinjet",
    owns_integrations: false,
};
const ZYPPER: Manager = Manager {
    kind: ManagerKind::Rpm,
    name: "zypper",
    upgrade: "sudo zypper update quinjet",
    owns_integrations: true,
};

const SYSTEM_PATH: &str = "/usr/bin/quinjet";
const CONTAINER_VARIABLE: &str = "QUINJET_CONTAINER_IMAGE";

pub(super) fn manager(executable: &Path) -> Option<Manager> {
    let resolved = executable.canonicalize();
    let path = resolved.as_deref().unwrap_or(executable);
    path_manager(path)
        .or_else(|| python_manages(path).then_some(PIP))
        .or_else(|| std::env::var_os(CONTAINER_VARIABLE).map(|_| CONTAINER))
        .or_else(|| system_manager(path))
}

pub(super) fn owns_integrations_for_running_executable() -> bool {
    std::env::current_exe() // nosemgrep: rust.lang.security.current-exe.current-exe
        .is_ok_and(|executable| {
            manager(&executable).is_some_and(|manager| manager.owns_integrations)
        })
}

fn path_manager(path: &Path) -> Option<Manager> {
    if ["/snap", "/var/lib/snapd/snap"]
        .into_iter()
        .any(|mount| path.starts_with(Path::new(mount).join(PROGRAM)))
    {
        return Some(SNAP);
    }
    if path.starts_with("/nix/store") {
        return Some(NIX);
    }
    let path_text = path.to_string_lossy();
    let names = path_text
        .split(['/', '\\'])
        .filter(|name| !name.is_empty())
        .collect::<Vec<_>>();
    let found = |pattern: &[&str], last: fn(&str) -> bool| {
        names.windows(pattern.len() + 1).any(|parts| {
            parts
                .iter()
                .zip(pattern)
                .all(|(name, expected)| name.eq_ignore_ascii_case(expected))
                && parts.last().is_some_and(|name| last(name))
        })
    };
    let quinjet = |name: &str| name.eq_ignore_ascii_case(PROGRAM);
    [
        (found(&["Cellar"], |name| name == PROGRAM), HOMEBREW),
        (
            found(&["Microsoft", "WinGet", "Packages"], |name| {
                name.starts_with("Pulkitxm.Quinjet_")
            }),
            WINGET,
        ),
        (found(&["chocolatey", "lib"], quinjet), CHOCOLATEY),
        (found(&["scoop", "apps"], quinjet), SCOOP),
        (
            found(&["node_modules", "@pulkitxm"], |name| {
                name.starts_with("quinjet-")
            }),
            NPM,
        ),
        (
            found(&["installs"], |name| name == "github-pulkitxm-quinjet"),
            MISE,
        ),
        (found(&["pipx", "venvs"], quinjet), PIPX),
        (names.contains(&"uv") && found(&["tools"], quinjet), UV_TOOL),
        (
            names.contains(&"uv") && names.iter().any(|name| name.starts_with("archive-v")),
            UVX,
        ),
    ]
    .into_iter()
    .find_map(|(matched, manager)| matched.then_some(manager))
}

fn python_manages(path: &Path) -> bool {
    let Some(prefix) = path.parent().and_then(Path::parent) else {
        return false;
    };
    let has_distribution = |site_packages: &Path| {
        std::fs::read_dir(site_packages).is_ok_and(|entries| {
            entries.flatten().any(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                name.starts_with("quinjet-") && name.ends_with(".dist-info")
            })
        })
    };
    if has_distribution(&prefix.join("Lib").join("site-packages")) {
        return true;
    }
    std::fs::read_dir(prefix.join("lib")).is_ok_and(|entries| {
        entries.flatten().any(|entry| {
            entry.file_name().to_string_lossy().starts_with("python")
                && has_distribution(&entry.path().join("site-packages"))
        })
    })
}

fn system_manager(path: &Path) -> Option<Manager> {
    if path != Path::new(SYSTEM_PATH) {
        return None;
    }
    let owner = |program: &str, args: &[&str]| {
        Command::new(program)
            .args(args)
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
    };
    if owner("dpkg-query", &["--search", SYSTEM_PATH])
        .is_some_and(|output| apt_query_matches(&output))
    {
        return Some(APT);
    }
    if owner(
        "rpm",
        &["--query", "--file", "--queryformat", "%{NAME}", SYSTEM_PATH],
    )
    .is_some_and(|output| output.trim() == PROGRAM)
    {
        return Some(if Path::new("/usr/bin/zypper").exists() {
            ZYPPER
        } else {
            DNF
        });
    }
    if owner("apk", &["info", "--who-owns", SYSTEM_PATH])
        .is_some_and(|output| apk_query_matches(&output))
    {
        return Some(APK);
    }
    owner("pacman", &["--query", "--owns", "--quiet", SYSTEM_PATH])
        .is_some_and(|output| output.trim() == "quinjet-bin")
        .then_some(AUR)
}

fn apt_query_matches(output: &str) -> bool {
    output.lines().any(|line| {
        line.split_once(": ").is_some_and(|(package, path)| {
            (package == PROGRAM || package.starts_with("quinjet:")) && path == SYSTEM_PATH
        })
    })
}

fn apk_query_matches(output: &str) -> bool {
    output.lines().any(|line| {
        line.rsplit_once(" is owned by ")
            .is_some_and(|(path, package)| {
                path == SYSTEM_PATH
                    && package.strip_prefix("quinjet-").is_some_and(|version| {
                        version.starts_with(|first: char| first.is_ascii_digit())
                    })
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homebrew_cellars_are_managed() {
        for path in [
            "/opt/homebrew/Cellar/quinjet/0.0.6/bin/quinjet",
            "/usr/local/Cellar/quinjet/0.0.6/bin/quinjet",
            "/home/linuxbrew/.linuxbrew/Cellar/quinjet/0.0.6/bin/quinjet",
        ] {
            assert_eq!(path_manager(Path::new(path)), Some(HOMEBREW));
        }
    }

    #[test]
    fn snap_mounts_are_managed() {
        for path in [
            "/snap/quinjet/42/bin/quinjet",
            "/snap/quinjet/x1/bin/quinjet",
            "/var/lib/snapd/snap/quinjet/42/bin/quinjet",
        ] {
            assert_eq!(path_manager(Path::new(path)), Some(SNAP));
        }
    }

    #[test]
    fn nix_store_is_managed() {
        let path = Path::new("/nix/store/0a1b2c3d-quinjet-0.0.98/bin/quinjet");
        assert_eq!(path_manager(path), Some(NIX));
    }

    #[test]
    fn windows_package_directories_are_managed() {
        for (path, manager) in [
            (
                r"C:\Users\pat\AppData\Local\Microsoft\WinGet\Packages\Pulkitxm.Quinjet_Microsoft.Winget.Source_8wekyb3d8bbwe\quinjet.exe",
                WINGET,
            ),
            (
                r"C:\ProgramData\chocolatey\lib\quinjet\tools\quinjet.exe",
                CHOCOLATEY,
            ),
            (
                r"C:\Users\pat\scoop\apps\quinjet\current\quinjet.exe",
                SCOOP,
            ),
            (
                r"C:\ProgramData\scoop\apps\quinjet\0.0.98\quinjet.exe",
                SCOOP,
            ),
        ] {
            assert_eq!(path_manager(Path::new(path)), Some(manager), "{path}");
        }
    }

    #[test]
    fn npm_platform_packages_are_managed() {
        for path in [
            "/usr/local/lib/node_modules/@pulkitxm/quinjet/node_modules/@pulkitxm/quinjet-linux-x64/bin/quinjet",
            "/home/pat/.local/share/pnpm/global/5/node_modules/.pnpm/@pulkitxm+quinjet-linux-arm64@0.0.98/node_modules/@pulkitxm/quinjet-linux-arm64/bin/quinjet",
            "/Users/pat/.bun/install/global/node_modules/@pulkitxm/quinjet-darwin-arm64/bin/quinjet",
            r"C:\Users\pat\AppData\Roaming\npm\node_modules\@pulkitxm\quinjet\node_modules\@pulkitxm\quinjet-win32-x64\bin\quinjet.exe",
        ] {
            assert_eq!(path_manager(Path::new(path)), Some(NPM), "{path}");
        }
    }

    #[test]
    fn tool_environments_are_managed() {
        for (path, manager) in [
            (
                "/home/pat/.local/share/pipx/venvs/quinjet/bin/quinjet",
                PIPX,
            ),
            (r"C:\Users\pat\pipx\venvs\quinjet\Scripts\quinjet.exe", PIPX),
            (
                "/home/pat/.local/share/uv/tools/quinjet/bin/quinjet",
                UV_TOOL,
            ),
            (
                r"C:\Users\pat\AppData\Roaming\uv\data\tools\quinjet\Scripts\quinjet.exe",
                UV_TOOL,
            ),
            ("/home/pat/.cache/uv/archive-v0/K4fZ1a/bin/quinjet", UVX),
            (
                "/home/pat/.local/share/mise/installs/github-pulkitxm-quinjet/0.0.98/quinjet",
                MISE,
            ),
        ] {
            assert_eq!(path_manager(Path::new(path)), Some(manager), "{path}");
        }
    }

    #[test]
    fn pip_environments_are_recognized_by_their_distribution() {
        let prefix = tempfile::tempdir().unwrap();
        let site_packages = prefix
            .path()
            .join("lib")
            .join("python3.13")
            .join("site-packages");
        std::fs::create_dir_all(site_packages.join("quinjet-0.0.98.dist-info")).unwrap();
        let executable = prefix.path().join("bin").join(PROGRAM);
        assert!(python_manages(&executable));

        let other = tempfile::tempdir().unwrap();
        let site_packages = other
            .path()
            .join("lib")
            .join("python3.13")
            .join("site-packages");
        std::fs::create_dir_all(site_packages.join("requests-2.32.0.dist-info")).unwrap();
        assert!(!python_manages(&other.path().join("bin").join(PROGRAM)));
    }

    #[test]
    fn apt_query_requires_the_quinjet_package_and_path() {
        assert!(apt_query_matches("quinjet: /usr/bin/quinjet\n"));
        assert!(apt_query_matches("quinjet:amd64: /usr/bin/quinjet\n"));
        assert!(!apt_query_matches("other: /usr/bin/quinjet\n"));
        assert!(!apt_query_matches("quinjet: /usr/local/bin/quinjet\n"));
    }

    #[test]
    fn apk_query_requires_the_quinjet_package_and_path() {
        assert!(apk_query_matches(
            "/usr/bin/quinjet is owned by quinjet-0.0.98-r1\n"
        ));
        assert!(!apk_query_matches(
            "/usr/bin/quinjet is owned by quinjet-tools-1.0-r0\n"
        ));
        assert!(!apk_query_matches(
            "/usr/local/bin/quinjet is owned by quinjet-0.0.98-r1\n"
        ));
    }

    #[test]
    fn integrations_belong_to_managers_that_ship_them() {
        for manager in [APK, APT, CONTAINER, DNF, HOMEBREW, NIX, SNAP, ZYPPER] {
            assert!(manager.owns_integrations, "{}", manager.name);
        }
        for manager in [
            AUR, CHOCOLATEY, MISE, NPM, PIP, PIPX, SCOOP, UV_TOOL, UVX, WINGET,
        ] {
            assert!(!manager.owns_integrations, "{}", manager.name);
        }
    }

    #[test]
    fn other_installations_are_left_alone() {
        for path in [
            "/usr/local/bin/quinjet",
            "/home/pat/.cargo/bin/quinjet",
            "/opt/homebrew/Cellar/git/2.51.0/bin/git",
            "/home/pat/Cellar/downloads/quinjet",
            "/home/pat/snap/quinjet/common/quinjet",
            "/snap/bin/quinjet",
            "/snap/quinjet-beta/42/bin/quinjet",
            "/home/pat/node_modules/quinjet/bin/quinjet",
            "/home/pat/projects/tools/quinjet/quinjet",
            r"C:\Users\pat\.cargo\bin\quinjet.exe",
            r"C:\tools\chocolatey\quinjet.exe",
        ] {
            assert_eq!(path_manager(Path::new(path)), None, "{path}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn prefix_symlink_resolves_to_the_cellar() {
        use std::os::unix::fs::symlink;

        let directory = tempfile::tempdir().unwrap();
        let executable = directory
            .path()
            .join("Cellar")
            .join(PROGRAM)
            .join("1.2.3")
            .join("bin")
            .join(PROGRAM);
        std::fs::create_dir_all(executable.parent().unwrap()).unwrap();
        std::fs::write(&executable, []).unwrap();
        let prefix_bin = directory.path().join("bin");
        std::fs::create_dir_all(&prefix_bin).unwrap();
        let linked = prefix_bin.join(PROGRAM);
        symlink(executable, &linked).unwrap();

        assert_eq!(manager(&linked), Some(HOMEBREW));
    }
}
