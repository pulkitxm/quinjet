"use strict";

const packages = {
  "darwin arm64": "@pulkitxm/quinjet-darwin-arm64",
  "darwin x64": "@pulkitxm/quinjet-darwin-x64",
  "linux arm64": "@pulkitxm/quinjet-linux-arm64",
  "linux x64": "@pulkitxm/quinjet-linux-x64",
  "win32 x64": "@pulkitxm/quinjet-win32-x64",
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
    throw new Error(`the ${name} package is missing. Reinstall without --no-optional: npm install --global @pulkitxm/quinjet`);
  }
}

module.exports = { binaryPath };
