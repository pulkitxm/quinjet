{
  description = "A fast, live, keyboard-first Git source-control interface for the terminal";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "x86_64-darwin"
        "aarch64-darwin"
      ];
      forEach = f: nixpkgs.lib.genAttrs systems (system: f nixpkgs.legacyPackages.${system});
      manifest = (builtins.fromTOML (builtins.readFile ./Cargo.toml)).package;
    in
    {
      packages = forEach (pkgs: rec {
        quinjet = pkgs.rustPlatform.buildRustPackage {
          pname = "quinjet";
          inherit (manifest) version;
          src = pkgs.lib.fileset.toSource {
            root = ./.;
            fileset = pkgs.lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./src
            ];
          };
          cargoLock.lockFile = ./Cargo.lock;
          doCheck = false;
          nativeBuildInputs = [
            pkgs.installShellFiles
            pkgs.makeWrapper
          ];
          postInstall = ''
            installShellCompletion --cmd quinjet \
              --bash <($out/bin/quinjet completions bash) \
              --fish <($out/bin/quinjet completions fish) \
              --zsh <($out/bin/quinjet completions zsh)
            $out/bin/quinjet man > quinjet.1
            installManPage quinjet.1
            ln -s quinjet $out/bin/q
            wrapProgram $out/bin/quinjet --suffix PATH : ${pkgs.lib.makeBinPath [ pkgs.git ]}
          '';
          meta = {
            inherit (manifest) description;
            homepage = "https://quinjet.pulkit.page";
            license = pkgs.lib.licenses.mit;
            mainProgram = "quinjet";
          };
        };
        default = quinjet;
      });

      apps = forEach (pkgs: {
        default = {
          type = "app";
          program = "${self.packages.${pkgs.stdenv.hostPlatform.system}.quinjet}/bin/quinjet";
        };
      });
    };
}
