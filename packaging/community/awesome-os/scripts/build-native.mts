// SPDX-FileCopyrightText: 2026 Vansh Singh Ruhela (rootcoder007)
// SPDX-License-Identifier: GPL-3.0-or-later
/**
 * @file scripts/build-native.mts
 * @description Builds the pacwiz binary from this checkout and writes
 * prebuilt/manifest with a digest for the platform it actually built on, plus a
 * reproducible pin of the source it was built from.
 *
 *   node scripts/build-native.mts                 # build, stage, hash, write
 *   node scripts/build-native.mts --dry-run       # build only
 *   node scripts/build-native.mts --build-dir X   # reuse a cargo target dir
 *
 * Requires: a Rust toolchain (stable) and cargo. Nothing else; the binary has no
 * runtime dependency outside the operating system.
 */
import { createHash } from 'node:crypto';
import { execFileSync } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));

/** The workspace root: the first directory up from here holding core/Cargo.toml. */
function repoRoot(start: string): string {
  let dir = resolve(start);
  for (let i = 0; i < 8; i++) {
    if (existsSync(join(dir, 'core', 'Cargo.toml'))) return dir;
    dir = dirname(dir);
  }
  throw new Error('no core/Cargo.toml above ' + start);
}

const args = process.argv.slice(2);
const dryRun = args.includes('--dry-run');
const root = repoRoot(here);
const carc = join(root, 'core');
// The binary is the artifact, so point cargo at a caller-chosen target dir or
// the system temp one: a recipe run should not litter the checkout.
const targetDir = args.includes('--build-dir')
  ? resolve(args[args.indexOf('--build-dir') + 1])
  : join(tmpdir(), 'awesome-os-pacwiz');
const platform = {
  'linux:x64': 'linux_x86_64',
  'linux:arm64': 'linux_aarch64',
  'darwin:arm64': 'darwin_arm64',
  'darwin:x64': 'darwin_x86_64',
  'win32:x64': 'win32_x86_64',
}[`${process.platform}:${process.arch}`];
if (!platform) throw new Error(`unsupported host ${process.platform}/${process.arch}`);

// [package] version only: dependency lines also carry a version key.
const version = (() => {
  const toml = readFileSync(join(carc, 'Cargo.toml'), 'utf8');
  const section = toml.split(/^\[[^\]]+\]$/m).find((chunk, i) => i === 1);
  const m = (section ?? toml).match(/^\s*version\s*=\s*"([0-9]+(?:\.[0-9]+)*)"/m);
  if (!m) throw new Error('no version in the [package] section of core/Cargo.toml');
  return m[1];
})();

const sha256 = (buf: Buffer) => createHash('sha256').update(buf).digest('hex');
const run = (cmd: string, argv: string[], cwd = root) => {
  console.log(`$ ${cmd} ${argv.join(' ')}`);
  execFileSync(cmd, argv, { cwd, stdio: 'inherit', env: { ...process.env, CARGO_TARGET_DIR: targetDir } });
};

run('cargo', ['build', '--release', '--locked'], carc);
if (dryRun) {
  console.log('dry run: built, nothing staged');
  process.exit(0);
}

const binary = join(targetDir, 'release', platform.startsWith('win') ? 'pacwiz.exe' : 'pacwiz');
if (!existsSync(binary)) throw new Error('cargo did not produce ' + binary);

const stage = join(root, 'prebuilt', platform);
rmSync(stage, { recursive: true, force: true });
mkdirSync(stage, { recursive: true });
writeFileSync(join(stage, platform.startsWith('win') ? 'pacwiz.exe' : 'pacwiz'), readFileSync(binary));
// The licence texts travel with the binary; LICENSES/ is REUSE's own directory.
writeFileSync(join(stage, 'LICENSE'), readFileSync(join(root, 'LICENSE')));
for (const entry of readdirSync(join(root, 'LICENSES'))) {
  mkdirSync(join(stage, 'LICENSES'), { recursive: true });
  writeFileSync(join(stage, 'LICENSES', entry), readFileSync(join(root, 'LICENSES', entry)));
}

const sums: string[] = [];
const walk = (dir: string) => {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const full = join(dir, entry.name);
    if (entry.isDirectory()) walk(full);
    else sums.push(`${relative(stage, full).replaceAll('\\', '/')}  ${sha256(readFileSync(full))}`);
  }
};
walk(stage);
writeFileSync(join(stage, 'SHA256SUMS'), sums.sort().join('\n') + '\n');

const layer = join(root, 'prebuilt', `pacwiz-${version}-${platform}.tar.gz`);
execFileSync('tar', ['--sort=name', '--mtime=@0', '--owner=0', '--group=0', '--numeric-owner', '-czf', layer, '-C', stage, '.']);
const digest = sha256(readFileSync(layer));

const commit = execFileSync('git', ['rev-parse', 'HEAD'], { cwd: root, encoding: 'utf8' }).trim();
// Reproducible on every machine, unlike a compiled layer whose build-ids move.
const sourceDigest = sha256(execFileSync('git', ['archive', '--format=tar', 'HEAD'], { cwd: root, maxBuffer: 1 << 28 }));

const manifest = [
  '# Release layers for cap-pacwiz (data-only, SHA-256 pinned)',
  `# Written by scripts/build-native.mts for commit ${commit.slice(0, 12)}`,
  '# Only platforms that were built appear below. A digest for a platform',
  '# nobody built is a guess, and a packager downstream will pin it.',
  `version=${version}`,
  `source_commit=${commit}`,
  `source=${sourceDigest}`,
  `release=https://github.com/rootcoder007/pacwiz/releases/tag/v${version}`,
  `${platform}=${digest}`,
  '',
].join('\n');
writeFileSync(join(root, 'prebuilt', 'manifest'), manifest);

// Manifest is data, the layer is output: keep a careless git add away from it.
const SPDX_ID = '# SPDX-License' + '-Identifier: ';
writeFileSync(join(root, 'prebuilt', '.gitignore'),
  '# SPDX-FileCopyrightText: 2026 Vansh Singh Ruhela (rootcoder007)\n' +
  SPDX_ID + 'GPL-3.0-or-later\n' +
  '*\n!.gitignore\n!manifest\n');

console.log(`\nbuilt pacwiz ${version} for ${platform}`);
console.log(`  ${sums.length} files staged (${statSync(binary).size} byte binary), source pin ${sourceDigest.slice(0, 12)}`);
console.log(`  ${relative(root, layer)} -> ${digest}`);
