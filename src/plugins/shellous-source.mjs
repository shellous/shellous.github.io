// Reads the shellous content vendored in vendor/shellous (written by
// scripts/sync-shellous.mjs), and cuts pieces out of it for the docs: whole
// files, marked regions, Rust items and the crate-level doc example. Nothing
// here touches the network: the site only changes when vendor/ does.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

// The project root. Not relative to this file: Astro bundles it into dist/ for
// prerendering. Astro runs from the project root.
const root = process.cwd();
const vendored = join(root, 'vendor/shellous');
const infoPath = join(vendored, 'shellous.json');

let info;
/** Version, features, CLI usage, modules, crates: see scripts/sync-shellous.mjs. */
export function shellous() {
	if (info) return info;
	if (!existsSync(infoPath)) {
		throw new Error('vendor/shellous/shellous.json is missing: run `pnpm sync` (inside `nix develop`)');
	}
	info = JSON.parse(readFileSync(infoPath, 'utf8'));
	return info;
}

/**
 * The public API of every crate (vendor/shellous/api/<crate>.rs, written by
 * scripts/api-sheet.mjs), split at its `// @section <path>` markers:
 * `[{ name, version, description, sections: [{ path, code }] }]`.
 */
export function apiSheet() {
	return shellous().crates.map((c) => {
		const file = join(vendored, 'api', `${c.name}.rs`);
		if (!existsSync(file)) throw new Error(`vendor/shellous/api/${c.name}.rs is missing: run \`pnpm sync\``);
		const sections = readFileSync(file, 'utf8')
			.split(/^\/\/ @section /m)
			.filter((s) => s.trim())
			.map((s) => {
				const nl = s.indexOf('\n');
				return { path: s.slice(0, nl).trim(), code: s.slice(nl + 1).trimEnd() };
			});
		return { ...c, sections };
	});
}

/** The cargo requirement users write: `0.1` for 0.x releases, `1` from 1.0. */
export function requirement(version = shellous().version) {
	const [major, minor] = version.split('.');
	return major === '0' ? `0.${minor}` : major;
}

/**
 * Reads a file: `snippets/...` from this repository, anything else from the
 * vendored shellous crate (vendor/shellous: `examples/*.rs`, `src/lib.rs`).
 */
export function readSource(path) {
	const own = path.startsWith('snippets/');
	const file = join(own ? root : vendored, path);
	if (!existsSync(file)) throw new Error(`${path} does not exist${own ? '' : ' in vendor/shellous'}`);
	return readFileSync(file, 'utf8');
}

const MARK = /^\s*\/\/ docs:(start|end)\b\s*(\S*)\s*$/;

/** Removes common indentation and blank lines at both ends. */
export function dedent(text) {
	const lines = text.replace(/\s+$/, '').split('\n');
	while (lines.length && !lines[0].trim()) lines.shift();
	const indent = Math.min(...lines.filter((l) => l.trim()).map((l) => l.match(/^\s*/)[0].length));
	return lines.map((l) => l.slice(indent)).join('\n');
}

/**
 * A region between `// docs:start [name]` and `// docs:end`. Without a name:
 * the unnamed region if there is one, else the whole file. Marker lines are
 * never shown.
 */
export function region(text, name = '') {
	const lines = text.split('\n');
	const starts = lines.flatMap((l, i) => {
		const m = l.match(MARK);
		return m && m[1] === 'start' ? [{ i, name: m[2] }] : [];
	});
	const start = starts.find((s) => s.name === name);
	if (!start) {
		if (name) throw new Error(`no region "${name}"`);
		return dedent(lines.filter((l) => !MARK.test(l)).join('\n'));
	}
	const end = lines.findIndex((l, i) => i > start.i && l.match(MARK)?.[1] === 'end');
	if (end < 0) throw new Error(`region "${name}" has no // docs:end`);
	return dedent(
		lines
			.slice(start.i + 1, end)
			.filter((l) => !MARK.test(l))
			.join('\n'),
	);
}

/**
 * One Rust item, found by how it starts (`fn workspace`, `struct Battery`,
 * `impl View for Pill`), with the doc comments and attributes above it.
 */
export function item(text, signature) {
	const lines = text.split('\n');
	const words = signature.trim().split(/\s+/).map((w) => w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'));
	const re = new RegExp(`^\\s*(pub(\\([^)]*\\))?\\s+)?(const\\s+|async\\s+|unsafe\\s+)*${words.join('\\s+')}\\b`);
	let first = lines.findIndex((l) => re.test(l));
	if (first < 0) throw new Error(`no item "${signature}"`);
	let last = itemEnd(lines, first);
	while (first > 0 && /^\s*(\/\/\/|\/\/!|#\[|\/\/)/.test(lines[first - 1])) first--;
	return dedent(lines.slice(first, last + 1).join('\n'));
}

/** The line where the item starting at `from` ends: its closing brace or `;`. */
function itemEnd(lines, from) {
	let depth = 0;
	let opened = false;
	let block = false; // inside /* */
	for (let n = from; n < lines.length; n++) {
		const l = lines[n];
		for (let i = 0; i < l.length; i++) {
			const c = l[i];
			if (block) {
				if (c === '*' && l[i + 1] === '/') (block = false), i++;
				continue;
			}
			if (c === '/' && l[i + 1] === '/') break;
			if (c === '/' && l[i + 1] === '*') {
				block = true;
				i++;
			} else if (c === '"') {
				// Skip a string literal (raw strings without # are rare in these files).
				for (i++; i < l.length && l[i] !== '"'; i++) if (l[i] === '\\') i++;
			} else if (c === "'" && l[i + 2] === "'") {
				i += 2; // a char literal like '{'
			} else if (c === "'" && l[i + 1] === '\\') {
				i = l.indexOf("'", i + 2);
			} else if (c === '{' || c === '(' || c === '[') {
				depth++;
				if (c === '{') opened = true;
			} else if (c === '}' || c === ')' || c === ']') {
				depth--;
				if (depth === 0 && c === '}' && opened && !/^\s*[,;.)?]/.test(l.slice(i + 1))) return n;
			} else if (c === ';' && depth === 0) {
				return n;
			}
		}
	}
	throw new Error('unterminated item');
}

/**
 * Lines from the first one containing `from` to the next one containing `to`
 * (both included), for excerpts that are not a whole item. Without `to`, up
 * to where the block or statement opened on the `from` line closes.
 * `end: 'statement'`: past the `to` line, on to the end of its statement
 * (the next line ending in `;`), for statements rustfmt splits over lines.
 */
export function between(text, from, to, end) {
	const lines = text.split('\n');
	const a = lines.findIndex((l) => l.includes(from));
	if (a < 0) throw new Error(`no line containing "${from}"`);
	let b = to ? lines.findIndex((l, i) => i >= a && l.includes(to)) : itemEnd(lines, a);
	if (b < 0) throw new Error(`no line containing "${to}" after "${from}"`);
	if (end === 'statement') {
		while (b < lines.length && !lines[b].trimEnd().endsWith(';')) b++;
		if (b === lines.length) throw new Error(`the statement on the line containing "${to}" never ends`);
	} else if (end) {
		throw new Error(`unknown end="${end}" (expected "statement")`);
	}
	return dedent(lines.slice(a, b + 1).join('\n'));
}

/** The first code example of the crate-level `//!` docs, as rustdoc shows it. */
export function crateExample() {
	const lines = readSource('src/lib.rs')
		.split('\n')
		.filter((l) => /^\s*\/\/!/.test(l))
		.map((l) => l.replace(/^\s*\/\/! ?/, ''));
	const a = lines.findIndex((l) => l.startsWith('```'));
	const b = lines.findIndex((l, i) => i > a && l.startsWith('```'));
	if (a < 0 || b < 0) throw new Error('no doc example in src/lib.rs');
	return lines
		.slice(a + 1, b)
		.filter((l) => !/^#(\s|$)/.test(l))
		.join('\n');
}
