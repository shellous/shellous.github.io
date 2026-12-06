// Turns a crate's rustdoc JSON into its public API as Rust declarations:
// signatures only, no bodies, no docs. Used by scripts/sync-shellous.mjs to
// write vendor/shellous/api/<crate>.rs, which the cheatsheet page renders.
//
// Output is split into sections by marker lines, `// @section <title>`: one
// for each type and trait, one for the loose items (functions, constants,
// re-exports) of each module. The page uses the markers as box titles.
//
// `collapse`: module paths shown as `pub mod name { .. }` instead of in full
// (generated bindings and the like).

// Re-export lists are wrapped to fit a cheatsheet box.
const WIDTH = 64;

const last = (path) => path.split('::').pop();

export function renderCrate(doc, { collapse = [] } = {}) {
	const { index } = doc;
	const get = (id) => index[id];
	const rendered = new Set();
	const sections = [];

	// ---- types ------------------------------------------------------------

	function ty(t) {
		if (t == null) return '()';
		const [k, v] = Object.entries(t)[0];
		switch (k) {
			case 'resolved_path':
				return path(v);
			case 'generic':
			case 'primitive':
				return v;
			case 'borrowed_ref':
				return `&${v.lifetime ? v.lifetime + ' ' : ''}${v.is_mutable ? 'mut ' : ''}${ty(v.type)}`;
			case 'raw_pointer':
				return `*${v.is_mutable ? 'mut' : 'const'} ${ty(v.type)}`;
			case 'slice':
				return `[${ty(v)}]`;
			case 'array':
				return `[${ty(v.type)}; ${v.len}]`;
			case 'tuple':
				return v.length === 1 ? `(${ty(v[0])},)` : `(${v.map(ty).join(', ')})`;
			case 'impl_trait':
				return `impl ${bounds(v)}`;
			case 'dyn_trait': {
				const parts = v.traits.map((p) => forLt(p.generic_params) + path(p.trait));
				if (v.lifetime) parts.push(v.lifetime);
				return `dyn ${parts.join(' + ')}`;
			}
			case 'function_pointer': {
				const h = header(v.header);
				const ins = v.sig.inputs.map(([n, t]) => (n && n !== '_' ? `${n}: ${ty(t)}` : ty(t)));
				return `${forLt(v.generic_params)}${h}fn(${ins.join(', ')})${ret(v.sig.output)}`;
			}
			case 'qualified_path': {
				const self = ty(v.self_type);
				if (!v.trait || v.self_type.generic) return `${self}::${v.name}${args(v.args)}`;
				return `<${self} as ${path(v.trait)}>::${v.name}${args(v.args)}`;
			}
			case 'pat':
				return ty(v.type);
			case 'infer':
				return '_';
			default:
				return `/* ${k} */`;
		}
	}

	function path(p) {
		return last(p.path) + args(p.args);
	}

	function args(a) {
		if (!a) return '';
		if (a.angle_bracketed) {
			const parts = a.angle_bracketed.args.map((g) => {
				if (g.lifetime) return g.lifetime;
				if (g.type) return ty(g.type);
				if (g.const) return g.const.expr;
				return '_';
			});
			for (const c of a.angle_bracketed.constraints) {
				const b = c.binding;
				if (b.equality) {
					const term = b.equality.type ? ty(b.equality.type) : b.equality.constant?.expr;
					parts.push(`${c.name}${args(c.args)} = ${term}`);
				} else parts.push(`${c.name}${args(c.args)}: ${bounds(b.constraint)}`);
			}
			return parts.length ? `<${parts.join(', ')}>` : '';
		}
		if (a.parenthesized) {
			const { inputs, output } = a.parenthesized;
			return `(${inputs.map(ty).join(', ')})${ret(output)}`;
		}
		return '';
	}

	function bound(b) {
		if (b.trait_bound) {
			const m = { maybe: '?', maybe_const: '~const ' }[b.trait_bound.modifier] ?? '';
			return forLt(b.trait_bound.generic_params) + m + path(b.trait_bound.trait);
		}
		if (b.outlives) return b.outlives;
		if (b.use) return `use<${b.use.map((u) => u.lifetime ?? u.param ?? u).join(', ')}>`;
		return '';
	}
	const bounds = (bs) => bs.map(bound).join(' + ');

	/** `for<'a> ` from higher-ranked generic params. */
	function forLt(params) {
		const lts = (params ?? []).filter((p) => p.kind.lifetime).map((p) => p.name);
		return lts.length ? `for<${lts.join(', ')}> ` : '';
	}

	const ret = (out) => (out == null || (out.tuple && out.tuple.length === 0) ? '' : ` -> ${ty(out)}`);

	function header(h) {
		if (!h) return '';
		let s = '';
		if (h.is_const) s += 'const ';
		if (h.is_async) s += 'async ';
		if (h.is_unsafe) s += 'unsafe ';
		if (h.abi && h.abi !== 'Rust') {
			const name = typeof h.abi === 'string' ? h.abi : Object.keys(h.abi)[0];
			s += `extern "${name === 'Other' ? h.abi.Other : name}" `;
		}
		return s;
	}

	function generics(g) {
		const ps = (g?.params ?? [])
			.filter((p) => !p.kind.type?.is_synthetic)
			.map((p) => {
				const k = p.kind;
				if (k.lifetime) return k.lifetime.outlives.length ? `${p.name}: ${k.lifetime.outlives.join(' + ')}` : p.name;
				if (k.type) {
					let s = p.name;
					if (k.type.bounds.length) s += `: ${bounds(k.type.bounds)}`;
					if (k.type.default) s += ` = ${ty(k.type.default)}`;
					return s;
				}
				if (k.const) return `const ${p.name}: ${ty(k.const.type)}${k.const.default ? ` = ${k.const.default}` : ''}`;
				return p.name;
			});
		return ps.length ? `<${ps.join(', ')}>` : '';
	}

	function where(g) {
		const ps = (g?.where_predicates ?? []).map((w) => {
			if (w.bound_predicate) {
				const b = w.bound_predicate;
				return `${forLt(b.generic_params)}${ty(b.type)}: ${bounds(b.bounds)}`;
			}
			if (w.lifetime_predicate) return `${w.lifetime_predicate.lifetime}: ${w.lifetime_predicate.outlives.join(' + ')}`;
			if (w.eq_predicate) return `${ty(w.eq_predicate.lhs)} == ${ty(w.eq_predicate.rhs)}`;
			return '';
		});
		return ps.length ? ` where ${ps.join(', ')}` : '';
	}

	// ---- items --------------------------------------------------------------

	const vis = (item) => (item.visibility === 'public' ? 'pub ' : '');

	function fnSig(item, name = item.name, pub = vis(item)) {
		const f = item.inner.function;
		const ins = f.sig.inputs.map(([n, t]) => {
			if (n === 'self') {
				if (t.generic === 'Self') return 'self';
				const r = t.borrowed_ref;
				if (r && r.type.generic === 'Self') return `&${r.lifetime ? r.lifetime + ' ' : ''}${r.is_mutable ? 'mut ' : ''}self`;
				return `self: ${ty(t)}`;
			}
			return `${n}: ${ty(t)}`;
		});
		if (f.sig.is_c_variadic) ins.push('...');
		return `${pub}${header(f.header)}fn ${name}${generics(f.generics)}(${ins.join(', ')})${ret(f.sig.output)}${where(f.generics)};`;
	}

	/** Lines of one field list, indented. */
	function fields(ids, stripped) {
		const out = ids
			.map(get)
			.filter(Boolean)
			.map((f) => `    ${vis(f)}${f.name}: ${ty(f.inner.struct_field)},`);
		if (stripped) out.push('    ..');
		return out;
	}

	function tupleFields(ids) {
		return ids.map((id) => {
			const f = id == null ? null : get(id);
			return f ? `${vis(f)}${ty(f.inner.struct_field)}` : '_';
		});
	}

	/** Splits a type's impls into derived trait names, inherent impls and other trait impls. */
	function implsOf(ids, selfId) {
		const derives = [];
		const inherent = [];
		const traits = [];
		for (const id of ids) {
			const it = get(id);
			const imp = it?.inner.impl;
			if (!imp || imp.is_synthetic || imp.blanket_impl) continue;
			// rustdoc also lists impls that merely mention the type (`From<A> for B` on A).
			if (imp.for.resolved_path?.id !== selfId) continue;
			if (!imp.trait) inherent.push(it);
			else if (it.attrs.includes('automatically_derived')) {
				// derive(PartialEq) also implements this compiler-internal marker.
				// Some derive macros emit one impl per variant (derive_more's From).
				const name = last(imp.trait.path);
				if (name !== 'StructuralPartialEq' && !derives.includes(name)) derives.push(name);
			} else traits.push(it);
		}
		return { derives, inherent, traits };
	}

	function implHead(it) {
		const imp = it.inner.impl;
		const neg = imp.is_negative ? '!' : '';
		const tr = imp.trait ? `${neg}${path(imp.trait)} for ` : '';
		return `${imp.is_unsafe ? 'unsafe ' : ''}impl${generics(imp.generics)} ${tr}${ty(imp.for)}${where(imp.generics)}`;
	}

	/** An inherent impl block with its public items, or nothing. */
	function inherentBlock(it) {
		const lines = [];
		for (const id of it.inner.impl.items) {
			const m = get(id);
			if (!m || m.visibility !== 'public') continue;
			if (m.inner.function) lines.push('    ' + fnSig(m));
			else if (m.inner.assoc_const) lines.push(`    pub const ${m.name}: ${ty(m.inner.assoc_const.type)};`);
			else if (m.inner.assoc_type) lines.push(`    pub type ${m.name} = ${ty(m.inner.assoc_type.type)};`);
		}
		return lines.length ? [`${implHead(it)} {`, ...lines, '}'] : [];
	}

	function typeSection(item, name) {
		const k = Object.keys(item.inner)[0];
		const v = item.inner[k];
		const lines = [];
		const { derives, inherent, traits } = implsOf(v.impls ?? [], item.id);
		if (derives.length) lines.push(`#[derive(${derives.join(', ')})]`);
		const head = `${vis(item)}${k} ${name}${generics(v.generics)}`;

		if (k === 'struct' || k === 'union') {
			const kind = v.kind;
			if (kind === 'unit') lines.push(`${head}${where(v.generics)};`);
			else if (kind.tuple) lines.push(`${head}(${tupleFields(kind.tuple).join(', ')})${where(v.generics)};`);
			else {
				const { fields: fs, has_stripped_fields } = kind.plain ?? { fields: v.fields, has_stripped_fields: v.has_stripped_fields };
				const body = fields(fs, has_stripped_fields);
				if (body.length === 1 && body[0] === '    ..') lines.push(`${head}${where(v.generics)} { .. }`);
				else lines.push(`${head}${where(v.generics)} {`, ...body, '}');
			}
		} else if (k === 'enum') {
			lines.push(`${head}${where(v.generics)} {`);
			for (const id of v.variants) {
				const va = get(id);
				const vk = va.inner.variant.kind;
				const disc = va.inner.variant.discriminant ? ` = ${va.inner.variant.discriminant.expr}` : '';
				if (vk === 'plain') lines.push(`    ${va.name}${disc},`);
				else if (vk.tuple) lines.push(`    ${va.name}(${tupleFields(vk.tuple).join(', ')}),`);
				else {
					const body = fields(vk.struct.fields, vk.struct.has_stripped_fields).map((l) => l.trim());
					lines.push(`    ${va.name} { ${body.join(' ').replace(/,$/, '')} },`);
				}
			}
			if (v.has_stripped_variants) lines.push('    ..');
			lines.push('}');
		}

		for (const it of inherent) lines.push(...inherentBlock(it));
		for (const it of traits) lines.push(`${implHead(it)} {}`);
		return lines;
	}

	function traitSection(item, name) {
		const t = item.inner.trait;
		const sup = t.bounds.length ? `: ${bounds(t.bounds)}` : '';
		const lines = [`${vis(item)}${t.is_unsafe ? 'unsafe ' : ''}${t.is_auto ? 'auto ' : ''}trait ${name}${generics(t.generics)}${sup}${where(t.generics)} {`];
		for (const id of t.items) {
			const m = get(id);
			if (!m) continue;
			if (m.inner.function) lines.push('    ' + fnSig(m, m.name, ''));
			else if (m.inner.assoc_type) {
				const a = m.inner.assoc_type;
				const b = a.bounds.length ? `: ${bounds(a.bounds)}` : '';
				lines.push(`    type ${m.name}${generics(a.generics)}${b}${a.type ? ` = ${ty(a.type)}` : ''};`);
			} else if (m.inner.assoc_const) {
				const a = m.inner.assoc_const;
				lines.push(`    const ${m.name}: ${ty(a.type)}${a.value ? ` = ${a.value}` : ''};`);
			}
		}
		lines.push('}');
		// Implementations for types that have no section of their own (foreign
		// types, primitives, closures); local types list theirs in their section.
		for (const id of t.implementations) {
			const it = get(id);
			const imp = it?.inner.impl;
			if (!imp || imp.is_synthetic || imp.blanket_impl) continue;
			const target = imp.for.resolved_path && get(imp.for.resolved_path.id);
			if (target && target.crate_id === 0 && (target.inner.struct || target.inner.enum || target.inner.union)) continue;
			lines.push(`${implHead(it)} {}`);
		}
		return lines;
	}

	/** A loose item as one or more lines. */
	function loose(item, name) {
		const v = Object.values(item.inner)[0];
		switch (Object.keys(item.inner)[0]) {
			case 'function':
				return [fnSig(item, name)];
			case 'constant':
				return [`${vis(item)}const ${name}: ${ty(v.type)};`];
			case 'static':
				return [`${vis(item)}static ${v.is_mutable ? 'mut ' : ''}${name}: ${ty(v.type)};`];
			case 'type_alias':
				return [`${vis(item)}type ${name}${generics(v.generics)} = ${ty(v.type)};`];
			case 'macro':
				return [`macro_rules! ${name} { .. }`];
			case 'proc_macro':
				return [`${v.kind === 'derive' ? '#[proc_macro_derive]' : '#[proc_macro]'} ${name}`];
			default:
				return [];
		}
	}

	/** `pub use a::{b, c};` lines, grouped by source path. */
	function useLines(uses) {
		const groups = new Map();
		const out = [];
		for (const { source, name } of uses) {
			const i = source.lastIndexOf('::');
			if (i < 0) {
				out.push(`pub use ${source}${name !== source ? ` as ${name}` : ''};`);
				continue;
			}
			const prefix = source.slice(0, i);
			const leaf = source.slice(i + 2);
			if (!groups.has(prefix)) groups.set(prefix, []);
			groups.get(prefix).push(leaf === name || leaf === '*' ? leaf : `${leaf} as ${name}`);
		}
		for (const [prefix, names] of groups) {
			if (names.length === 1) out.push(`pub use ${prefix}::${names[0]};`);
			else {
				const one = `pub use ${prefix}::{${names.join(', ')}};`;
				if (one.length <= WIDTH) out.push(one);
				else out.push(`pub use ${prefix}::{`, ...wrap(names, 4, WIDTH), '};');
			}
		}
		return out;
	}

	function wrap(names, indent, width) {
		const lines = [];
		let line = '';
		for (const n of names) {
			const add = `${n},`;
			if (line && indent + line.length + 1 + add.length > width) {
				lines.push(' '.repeat(indent) + line);
				line = add;
			} else line = line ? `${line} ${add}` : add;
		}
		if (line) lines.push(' '.repeat(indent) + line);
		return lines;
	}

	// ---- walk the module tree ----------------------------------------------

	/** Entries reachable from a module, following re-exports of local items. */
	function entries(modId, seen = new Set()) {
		const out = [];
		if (seen.has(modId)) return out;
		seen.add(modId);
		for (const id of get(modId).inner.module.items) {
			const item = get(id);
			if (!item) continue;
			if (item.inner.use) {
				const u = item.inner.use;
				const target = u.id != null ? get(u.id) : null;
				if (target && target.crate_id === 0) {
					if (u.is_glob && target.inner.module) out.push(...entries(u.id, seen));
					else if (!u.is_glob) out.push({ item: target, name: u.name, via: { source: u.source, name: u.name } });
					continue;
				}
				out.push({ use: { source: u.source + (u.is_glob ? '::*' : ''), name: u.is_glob ? '*' : u.name } });
				continue;
			}
			out.push({ item, name: item.name });
		}
		return out;
	}

	function walk(modId, modPath) {
		const looseLines = [];
		const uses = [];
		const typeSections = [];
		const submodules = [];
		for (const e of entries(modId)) {
			if (e.use) {
				uses.push(e.use);
				continue;
			}
			const { item, name } = e;
			if (rendered.has(item.id)) {
				// Shown already (e.g. at the crate root): a re-export elsewhere stays a re-export.
				if (e.via) uses.push(e.via);
				continue;
			}
			const k = Object.keys(item.inner)[0];
			if (k === 'module') {
				rendered.add(item.id);
				const sub = `${modPath}::${name}`;
				if (collapse.includes(sub)) looseLines.push(`${vis(item)}mod ${name} { .. }`);
				else submodules.push([item.id, sub]);
			} else if (k === 'struct' || k === 'enum' || k === 'union') {
				rendered.add(item.id);
				typeSections.push({ title: `${modPath}::${name}`, lines: typeSection(item, name) });
			} else if (k === 'trait') {
				rendered.add(item.id);
				typeSections.push({ title: `${modPath}::${name}`, lines: traitSection(item, name) });
			} else {
				const lines = loose(item, name);
				if (lines.length) {
					rendered.add(item.id);
					looseLines.push(...lines);
				}
			}
		}
		const top = [...useLines(uses), ...looseLines];
		if (top.length) sections.push({ title: modPath, lines: top });
		sections.push(...typeSections);
		for (const [id, p] of submodules) walk(id, p);
	}

	const root = get(doc.root);
	walk(doc.root, root.name);
	return sections.map((s) => `// @section ${s.title}\n${s.lines.join('\n')}\n`).join('\n');
}
