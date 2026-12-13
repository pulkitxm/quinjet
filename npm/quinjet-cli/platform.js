"use strict";

const packages = {
  "darwin arm64": "quinjet-cli-darwin-arm64",
  "darwin x64": "quinjet-cli-darwin-x64",
  "linux arm64": "quinjet-cli-linux-arm64",
  "linux x64": "quinjet-cli-linux-x64",
  "win32 x64": "quinjet-cli-win32-x64",
};

function binaryPath() {
  const key = `${process.platform} ${process.arch}`;
  const name = packages[key];
  if (!name) {
    throw new Error(`no prebuilt binary for ${key}. Build from source: cargo install quinjet`);
  }
  try {
    return require.resolve(`${name}/bin/quinjet${process.platform === "win32" ? ".exe" : ""}`);
  } catch {
    throw new Error(`the ${name} package is missing. Reinstall without --no-optional: npm install --global quinjet-cli`);
  }
}

module.exports = { binaryPath };
