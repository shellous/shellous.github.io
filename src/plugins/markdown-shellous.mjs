// Fills the docs from the shellous source at build time (see
// scripts/shellous-src.mjs and README.md, "Content from shellous").
// An mdast plugin for Sätteri, Astro's Markdown processor.
//
// Placeholders, in text, inline code, inline HTML, links and code blocks:
//   {{version}}  the documented release, e.g. 0.1.0
//   {{req}}      the cargo requirement for it, e.g. 0.1
//
// Code blocks with an `include` attribute get their content from a file:
//   ```rust include="examples/bar.rs"                        whole file (facade crate)
//   ```rust include="examples/bar.rs" item="fn workspace"    one item, with its doc comments
//   ```rust include="examples/bar.rs" from="let app" to="});" lines between two text anchors
//   ```rust include="examples/bar.rs" from="match key {"     from a line to where its block closes
//   ```rust include="examples/bar.rs" from="fn main()" to="let power" end="statement"
//                                                            … to the end of the statement on the `to` line
//   ```rust include="snippets/launcher.rs" region="font"     a // docs:start font … // docs:end region
//   ```rust include="src/client.rs" crate="shellous-ipc"     a file of another crate
// `snippets/<name>.rs` is short for snippets/examples/<name>.rs in this repository.
//
// Generated content, one HTML comment on its own line:
//   <!-- shellous:features -->  the cargo features table
//   <!-- shellous:crates -->    the crate table
//   <!-- shellous:modules -->   the facade's public modules
//   <!-- shellous:usage -->     the `shellous` command's usage text

import { fileURLToPath } from 'node:url';
import { between, item, readSource, region, requirement, shellous } from './shellous-source.mjs';

const ATTR = /(\w+)="([^"]*)"/g;
const OWN = new Set(['include', 'item', 'region', 'from', 'to', 'end', 'crate']);

function placeholders(s) {
	if (!s || !s.includes('{{')) return s;
	const { version } = shellous();
	return s.replaceAll('{{version}}', version).replaceAll('{{req}}', requirement(version));
}

const where = (ctx) => (ctx.fileURL ? fileURLToPath(ctx.fileURL) : 'markdown');
const cellText = (s) => s.replaceAll('|', '\\|').replaceAll('\n', ' ');

const generators = {
	features() {
		const rows = shellous().features.map(
			(f) => `| \`${f.name}\` | ${f.default ? 'yes' : 'no'} | ${cellText(f.doc)} |`,
		);
		return { raw: ['| Feature | Default | What it adds |', '| --- | --- | --- |', ...rows].join('\n') };
	},
	crates() {
		const rows = shellous().crates.map(
			(c) =>
				`| [\`${c.name}\`](https://docs.rs/${c.name}) | ${cellText(c.description)} | ` +
				`[docs.rs](https://docs.rs/${c.name}) · [crates.io](https://crates.io/crates/${c.name}) |`,
		);
		return { raw: ['| Crate | What it is | Links |', '| --- | --- | --- |', ...rows].join('\n') };
	},
	modules() {
		// `pub mod x;` and `pub use some_crate as x;` in the facade's lib.rs.
		const src = readSource('src/lib.rs');
		const names = [...src.matchAll(/^pub (?:mod (\w+);|use (\w+)(?: as (\w+))?;)/gm)].map((m) => m[1] ?? m[3] ?? m[2]);
		return { raw: names.map((n) => `\`shellous::${n}\``).join(', ') };
	},
	usage() {
		const { usage } = shellous();
		if (!usage) throw new Error('the usage text was not found in shellous-ipc/src/client.rs');
		return { type: 'code', lang: 'text', meta: null, value: usage };
	},
};

/** The Sätteri mdast plugin. */
export const shellousMarkdown = {
	name: 'shellous-content',

	code(node, ctx) {
		const attrs = Object.fromEntries([...(node.meta ?? '').matchAll(ATTR)].map((m) => [m[1], m[2]]));
		let value = node.value;
		if (attrs.include) {
			const path = attrs.include.replace(/^snippets\/(?!examples\/)/, 'snippets/examples/');
			try {
				const text = readSource(path, attrs.crate);
				if (attrs.item) value = item(text, attrs.item);
				else if (attrs.from) value = between(text, attrs.from, attrs.to, attrs.end);
				else value = region(text, attrs.region);
			} catch (e) {
				throw new Error(`${where(ctx)}: include="${attrs.include}": ${e.message}`);
			}
			// Hand the remaining attributes (title, mark, ...) to Expressive Code.
			const meta = node.meta.replace(ATTR, (all, key) => (OWN.has(key) ? '' : all)).trim();
			return { type: 'code', lang: node.lang, meta: meta || null, value: placeholders(value) };
		}
		if (value.includes('{{')) ctx.setField(node, 'value', placeholders(value));
	},

	html(node, ctx) {
		const m = node.value.trim().match(/^<!--\s*shellous:(\w+)\s*-->$/);
		if (m) {
			const generate = generators[m[1]];
			if (!generate) throw new Error(`${where(ctx)}: unknown <!-- shellous:${m[1]} -->`);
			return generate();
		}
		if (node.value.includes('{{')) ctx.setField(node, 'value', placeholders(node.value));
	},

	text(node, ctx) {
		if (node.value.includes('{{')) ctx.setField(node, 'value', placeholders(node.value));
	},

	inlineCode(node, ctx) {
		if (node.value.includes('{{')) ctx.setField(node, 'value', placeholders(node.value));
	},

	link(node, ctx) {
		if (node.url.includes('{{')) ctx.setField(node, 'url', placeholders(node.url));
	},
};

/**
 * Adds the plugin to Astro's Markdown processor, the way Starlight adds its
 * own (asides, heading links).
 */
export default function shellousContent() {
	return {
		name: 'shellous-content',
		hooks: {
			'astro:config:setup': ({ config, logger }) => {
				const processor = config.markdown?.processor;
				if (!processor?.options?.mdastPlugins) {
					logger.error('the Markdown processor takes no mdast plugins: shellous content is not filled in');
					throw new Error('shellous-content needs the Sätteri Markdown processor');
				}
				processor.options.mdastPlugins.push(shellousMarkdown);
			},
		},
	};
}
