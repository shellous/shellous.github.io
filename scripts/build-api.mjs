// Builds the Rustdoc API reference of the shellous workspace and copies it
// into dist/api, next to the Astro build.
//
//   SHELLOUS_SRC  path to the shellous Rust workspace (default: ../shellous)
//   SKIP_API=1    skip this step (quick content-only builds)
//
// Run inside `nix develop`, which provides cargo, rustc, pkg-config and wayland.

import { spawnSync } from 'node:child_process';
import { cpSync, existsSync, mkdirSync, rmSync, writeFileSync } from 'node:fs';
import { resolve } from 'node:path';

const root = resolve(import.meta.dirname, '..');
const dist = resolve(root, 'dist');
const out = resolve(dist, 'api');

if (process.env.SKIP_API === '1') {
	console.log('[api] SKIP_API=1: skipping the Rustdoc reference');
	process.exit(0);
}

const src = resolve(root, process.env.SHELLOUS_SRC ?? '../shellous');
const manifest = resolve(src, 'Cargo.toml');
if (!existsSync(manifest)) {
	console.error(`[api] no Cargo.toml at ${src}`);
	console.error('[api] set SHELLOUS_SRC to the shellous workspace, or SKIP_API=1 to skip the API reference');
	process.exit(1);
}
if (!existsSync(dist)) {
	console.error('[api] dist/ does not exist: run `astro build` first');
	process.exit(1);
}

const target = resolve(root, '.cache/rustdoc');
mkdirSync(target, { recursive: true });

console.log(`[api] cargo doc for ${src}`);
const result = spawnSync(
	'cargo',
	['doc', '--no-deps', '--workspace', '--lib', '--all-features', '--locked', '--manifest-path', manifest],
	{
		stdio: 'inherit',
		env: { ...process.env, CARGO_TARGET_DIR: target },
	},
);
if (result.error) {
	console.error(`[api] could not run cargo: ${result.error.message}`);
	process.exit(1);
}
if (result.status !== 0) process.exit(result.status ?? 1);

rmSync(out, { recursive: true, force: true });
cpSync(resolve(target, 'doc'), out, { recursive: true });
// /api/ forwards to the facade crate, unless rustdoc wrote its own crate list.
const index = resolve(out, 'index.html');
if (!existsSync(index)) {
	writeFileSync(
		index,
		'<!doctype html><meta charset="utf-8"><title>shellous API</title>' +
			'<meta http-equiv="refresh" content="0; url=shellous/index.html">' +
			'<a href="shellous/index.html">shellous API reference</a>\n',
	);
}
console.log(`[api] wrote ${out}`);
