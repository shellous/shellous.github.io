// Refreshes vendor/shellous: the copy of shellous content the docs are built
// from (version, example sources, crate docs, features, crate list, CLI usage).
// The build itself reads only that committed copy and needs no network, so a
// new shellous release never changes or breaks the site until someone runs
// this, reviews the diff and commits it.
//
//   default           the latest release on crates.io
//   SHELLOUS_VERSION  a specific crates.io release, e.g. 0.1.0
//   SHELLOUS_SRC      a local shellous workspace (preview unreleased docs)
//
// Run inside `nix develop`, which provides cargo.

import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { renderCrate } from './api-sheet.mjs';
import { crate, fail, localDependency, root, vendored, writeSnippetCrate } from './snippet-crate.mjs';

async function latestRelease() {
	const res = await fetch('https://crates.io/api/v1/crates/shellous', {
		headers: { 'User-Agent': 'shellous-website-build' },
	}).catch((e) => fail(`cannot reach crates.io: ${e.message}`));
	if (!res.ok) fail(`crates.io answered ${res.status}`);
	const { crate } = await res.json();
	return crate.max_stable_version ?? crate.max_version;
}

// --- resolve the shellous source through cargo -------------------------------

let dependency = localDependency();
if (dependency) {
	console.log(`[shellous] local source ${process.env.SHELLOUS_SRC}`);
} else {
	const version = process.env.SHELLOUS_VERSION || (await latestRelease());
	dependency = `"=${version}"`;
	console.log(`[shellous] crates.io release ${version}`);
}
writeSnippetCrate(dependency);

const meta = spawnSync('cargo', ['metadata', '--format-version', '1', '--manifest-path', join(crate, 'Cargo.toml')], {
	encoding: 'utf8',
	maxBuffer: 64 * 1024 * 1024,
	stdio: ['ignore', 'pipe', 'inherit'],
});
if (meta.error) fail(`could not run cargo: ${meta.error.message}`);
if (meta.status !== 0) fail('cargo metadata failed');
const { packages } = JSON.parse(meta.stdout);

const pkgs = packages.filter(
	(p) => (p.name === 'shellous' || p.name.startsWith('shellous-')) && p.name !== 'shellous-docs-snippets',
);
const facadePkg = pkgs.find((p) => p.name === 'shellous');
if (!facadePkg) fail('shellous is missing from cargo metadata');
const rootOf = (p) => dirname(p.manifest_path);
const facade = rootOf(facadePkg);

// --- extract what the docs show -----------------------------------------------

/** `[features]` of a manifest, with the `#` comment above each feature. */
function features(dir) {
	// A published crate keeps its original, commented manifest as Cargo.toml.orig.
	const file = existsSync(join(dir, 'Cargo.toml.orig')) ? 'Cargo.toml.orig' : 'Cargo.toml';
	const lines = readFileSync(join(dir, file), 'utf8').split('\n');
	const out = [];
	let inFeatures = false;
	let comment = [];
	for (const line of lines) {
		const t = line.trim();
		if (t.startsWith('[')) {
			inFeatures = t === '[features]';
			comment = [];
			continue;
		}
		if (!inFeatures) continue;
		if (t.startsWith('#')) comment.push(t.replace(/^#\s?/, ''));
		else if (/^[\w-]+\s*=/.test(t)) {
			const name = t.split('=')[0].trim();
			out.push({ name, enables: [...t.matchAll(/"([^"]+)"/g)].map((m) => m[1]), doc: comment.join(' ') });
			comment = [];
		} else if (!t) comment = [];
	}
	const defaults = out.find((f) => f.name === 'default')?.enables ?? [];
	return out
		.filter((f) => f.name !== 'default')
		.map(({ name, doc }) => ({ name, doc, default: defaults.includes(name) }));
}

/** The `USAGE` string of the `shellous` command. */
function usage() {
	const ipc = pkgs.find((p) => p.name === 'shellous-ipc');
	if (!ipc) fail('shellous-ipc is missing from cargo metadata');
	const src = readFileSync(join(rootOf(ipc), 'src/client.rs'), 'utf8');
	const m = src.match(/const USAGE: &str = "((?:[^"\\]|\\.)*)";/s);
	if (!m) fail('USAGE not found in shellous-ipc/src/client.rs');
	return m[1]
		.replace(/\\\n\s*/g, '')
		.replace(/\\n/g, '\n')
		.replace(/\\t/g, '\t')
		.replace(/\\(["\\'])/g, '$1');
}

/** `pub mod x;` and `pub use some_crate as x;` in the facade's lib.rs. */
function modules() {
	const src = readFileSync(join(facade, 'src/lib.rs'), 'utf8');
	return [...src.matchAll(/^pub (?:mod (\w+);|use (\w+)(?: as (\w+))?;)/gm)].map((m) => m[1] ?? m[3] ?? m[2]);
}

const info = {
	version: facadePkg.version,
	features: features(facade),
	usage: usage(),
	modules: modules(),
	crates: pkgs
		.map((p) => ({ name: p.name, version: p.version, description: p.description ?? '' }))
		.sort((a, b) => (a.name === 'shellous' ? -1 : b.name === 'shellous' ? 1 : a.name.localeCompare(b.name))),
};

// --- write vendor/shellous ------------------------------------------------------

rmSync(vendored, { recursive: true, force: true });
mkdirSync(join(vendored, 'examples'), { recursive: true });
mkdirSync(join(vendored, 'src'), { recursive: true });
copyFileSync(join(facade, 'src/lib.rs'), join(vendored, 'src/lib.rs'));
for (const f of readdirSync(join(facade, 'examples')).filter((f) => f.endsWith('.rs'))) {
	copyFileSync(join(facade, 'examples', f), join(vendored, 'examples', f));
}
writeFileSync(join(vendored, 'shellous.json'), JSON.stringify(info, null, '\t') + '\n');

// The public API of every crate, as declarations, for the cheatsheet page.
// rustdoc's JSON output is unstable; RUSTC_BOOTSTRAP lets the stable
// toolchain produce it. It sees macro-generated items too.
// Modules shown as one line: shellous-gfx's generated OpenGL ES bindings.
const collapse = ['shellous_gfx::gl'];
mkdirSync(join(vendored, 'api'), { recursive: true });
for (const p of pkgs) {
	const doc = spawnSync(
		'cargo',
		['rustdoc', '-q', '--lib', '-p', `${p.name}@${p.version}`, '--manifest-path', join(crate, 'Cargo.toml'), '--', '-Zunstable-options', '--output-format', 'json'],
		{ stdio: ['ignore', 'inherit', 'inherit'], env: { ...process.env, RUSTC_BOOTSTRAP: '1' } },
	);
	if (doc.status !== 0) fail(`rustdoc failed for ${p.name}`);
	const file = p.name.replaceAll('-', '_');
	const json = JSON.parse(readFileSync(join(crate, 'target/doc', `${file}.json`), 'utf8'));
	writeFileSync(join(vendored, 'api', `${p.name}.rs`), renderCrate(json, { collapse }));
}

// The snippets embed the example font, as a user's project would.
const font = join(facade, 'examples/assets/VioletSans-Regular.otf');
if (existsSync(font)) {
	mkdirSync(join(root, 'snippets/assets'), { recursive: true });
	copyFileSync(font, join(root, 'snippets/assets/VioletSans-Regular.otf'));
}

// Astro caches rendered Markdown by file content, so a page whose included
// source changed would stay stale. Rendering all pages again takes seconds.
for (const store of ['.astro/data-store.json', 'node_modules/.astro/data-store.json']) {
	rmSync(join(root, store), { force: true });
}

console.log(`[shellous] ${info.crates.length} crates, version ${info.version} → vendor/shellous`);
console.log('[shellous] review `git diff vendor/`, run `pnpm check:snippets` and `pnpm build`, then commit');
