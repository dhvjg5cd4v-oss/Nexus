// Prepare a GitHub Releases manifest from an already signed Windows installer.
// This script needs the public key only. Never copy private keys into the repository.
import { createHash, createPublicKey, verify } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

const { version, plugins } = JSON.parse(
  readFileSync(
    new URL("../src-tauri/tauri.conf.json", import.meta.url),
    "utf8",
  ),
);
const directory = process.argv[2];
assert(directory, "Informe o diretório do instalador assinado");
const file = "Nexus_" + version + "_x64-setup.exe";
const exe = readFileSync(join(directory, file));
const signature = readFileSync(join(directory, file + ".sig"), "utf8").trim();
const decode = (s) => Buffer.from(s, "base64");
const key = decode(decode(plugins.updater.pubkey).toString().split(/\r?\n/)[1]);
const [, encoded, trusted, globalSignature] = decode(signature)
  .toString()
  .split(/\r?\n/);
const packet = decode(encoded);
assert.equal(packet.length, 74);
assert.equal(packet.subarray(0, 2).toString(), "ED");
assert(
  key.subarray(2, 10).equals(packet.subarray(2, 10)),
  "Chave de atualização diferente",
);
const publicKey = createPublicKey({
  format: "der",
  type: "spki",
  key: Buffer.concat([
    Buffer.from("302a300506032b6570032100", "hex"),
    key.subarray(10),
  ]),
});
const sig = packet.subarray(10);
const digest = createHash("blake2b512").update(exe).digest();
assert(verify(null, digest, publicKey, sig), "Assinatura inválida");
assert(trusted.startsWith("trusted comment: "));
const metadata = trusted.slice("trusted comment: ".length);
assert(
  verify(
    null,
    Buffer.concat([sig, Buffer.from(metadata)]),
    publicKey,
    decode(globalSignature),
  ),
  "Metadados alterados",
);
assert(
  metadata.split("\t").includes("version:" + version),
  "Versão incompatível",
);
assert(
  metadata.split("\t").includes("file:" + file),
  "Nome do instalador incompatível",
);
const url =
  "https://github.com/dhvjg5cd4v-oss/Nexus/releases/download/v" +
  version +
  "/" +
  file;
const manifest = {
  version,
  pub_date: new Date().toISOString(),
  platforms: { "windows-x86_64": { signature, url } },
};
writeFileSync(
  join(directory, "latest.json"),
  JSON.stringify(manifest, null, 2) + "\n",
);
writeFileSync(
  join(directory, "SHA256SUMS.txt"),
  createHash("sha256").update(exe).digest("hex") + "  " + file + "\n",
);
console.log("Assinatura e versão verificadas •", file);
