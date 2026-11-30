import { spawnSync } from "node:child_process";
import { readFileSync, writeFileSync, renameSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { resolve, dirname } from "node:path";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const output = resolve(root, "apps/desktop/src-tauri/icons");
const result = spawnSync(process.execPath, [
  resolve(root, "node_modules/@tauri-apps/cli/tauri.js"), "icon",
  resolve(root, "apps/desktop/assets/icon.svg"), "--output", output, "--png", "128",
], { cwd: root, stdio: "inherit" });
if (result.status !== 0) process.exit(result.status ?? 1);
renameSync(resolve(output, "128x128.png"), resolve(output, "icon.png"));
const png = readFileSync(resolve(output, "icon.png"));
// ICO directory with one PNG-encoded 128x128 RGBA image.
const header = Buffer.alloc(22);
header.writeUInt16LE(1, 2);
header.writeUInt16LE(1, 4);
header[6] = header[7] = 128;
header.writeUInt16LE(1, 10);
header.writeUInt16LE(32, 12);
header.writeUInt32LE(png.length, 14);
header.writeUInt32LE(22, 18);
writeFileSync(resolve(output, "icon.ico"), Buffer.concat([header, png]));
