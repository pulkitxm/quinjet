"use strict";

const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");
const { binaryPath } = require("./platform.js");

function linkNativeBinary() {
  if (process.platform === "win32") {
    return;
  }
  const binary = fs.realpathSync(binaryPath());
  execFileSync(binary, ["--version"], { stdio: "ignore" });
  const binDir = fs.realpathSync(path.join(__dirname, "bin"));
  for (const name of ["quinjet.js", "q.js"]) {
    const shim = path.join(binDir, name);
    const staged = `${shim}.${process.pid}`;
    fs.symlinkSync(path.relative(binDir, binary), staged);
    try {
      fs.renameSync(staged, shim);
    } catch (error) {
      fs.rmSync(staged, { force: true });
      throw error;
    }
  }
}

try {
  linkNativeBinary();
} catch {}
