<script lang="ts">
	// `workspace()` from examples/bar.rs:
	//   .height(20).radius(8)
	//   .width((move || if is_active.get() { 36 } else { 20 }).spring())
	//   .background((move || if is_active.get() { ACCENT } else { SURFACE }).animate(motion::NORMAL))
	//   text: .font_size(11).color((..BASE / TEXT..).animate(motion::NORMAL))
	//   plus a 6×6 red dot (show(fullscreen)) at the bottom-right: zstack().align(Align::End)
	import { untrack } from 'svelte';
	import { Animated, SNAPPY, UNIT, css, motion, rgba } from './motion.svelte';

	let { id, active, fullscreen, onclick }: { id: number; active: boolean; fullscreen: boolean; onclick: () => void } =
		$props();

	const ACCENT = rgba(0x89b4faff);
	const SURFACE = rgba(0x45475aff);
	const BASE = rgba(0x1e1e2eff);
	const TEXT = rgba(0xcdd6f4ff);

	const target = (on: boolean) => ({ width: [on ? 36 : 20], bg: on ? ACCENT : SURFACE, fg: on ? BASE : TEXT });
	// A new pill shows its first values at once; only later changes animate.
	const first = untrack(() => target(active));
	const width = new Animated(first.width);
	const bg = new Animated(first.bg, UNIT);
	const fg = new Animated(first.fg, UNIT);

	$effect(() => {
		const t = target(active);
		width.set(t.width, SNAPPY);
		bg.set(t.bg, motion.NORMAL);
		fg.set(t.fg, motion.NORMAL);
	});
</script>

<span class="ws">
	<button
		class="pill"
		style:width="{width.value[0]}px"
		style:background-color={css(bg.value)}
		style:color={css(fg.value)}
		aria-pressed={active}
		aria-label="Workspace {id}"
		{onclick}>{id}</button
	>
	{#if fullscreen}<span class="dot"></span>{/if}
</span>

<style>
	.ws {
		position: relative;
		display: grid;
		flex: none;
	}
	.pill {
		height: 20px;
		border: 0;
		border-radius: 8px;
		padding: 0;
		font: inherit;
		font-size: 11px;
		line-height: 20px;
		cursor: pointer;
	}
	.pill:focus-visible {
		outline: 2px solid #89b4fa;
		outline-offset: 2px;
	}
	.dot {
		position: absolute;
		right: 0;
		bottom: 0;
		width: 6px;
		height: 6px;
		border-radius: 3px;
		background: #f38ba8;
		pointer-events: none;
	}
</style>
