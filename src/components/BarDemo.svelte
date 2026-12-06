<script lang="ts">
	// A browser replica of shellous's examples/bar.rs: the same panels,
	// sizes, colors and animations. Animations run on a port of shellous's own
	// stepper (motion.svelte.ts). This is the only client-side script on the
	// landing page.
	import { onMount, untrack } from 'svelte';
	import BarPill from './BarPill.svelte';
	import { Animated, PX, UNIT, css, motion, rgba } from './motion.svelte';

	const TEXT = rgba(0xcdd6f4ff);
	const RED = rgba(0xf38ba8ff);
	const GREEN = rgba(0xa6e3a1ff);

	// --- state (signals in the Rust version) ---
	type Ws = { id: number; fullscreen: boolean };
	let workspaces = $state<Ws[]>([
		{ id: 1, fullscreen: false },
		{ id: 2, fullscreen: false },
		{ id: 3, fullscreen: true },
		{ id: 4, fullscreen: false },
	]);
	let active = $state(1);
	// `None` = no focused window: no title, and no gap.
	const titles: (string | null)[] = ['nvim main.rs', 'Firefox', null, 'foot', 'Spotify'];
	let titleIndex = $state(0);
	let title = $derived(titles[titleIndex]);
	let percent = $state(72);
	let charging = $state(false);
	let clock = $state('--:--');

	// Like the example: one timer per minute boundary, no polling.
	onMount(() => {
		let timer: ReturnType<typeof setTimeout>;
		const tick = () => {
			const now = new Date();
			clock = now.toTimeString().slice(0, 5);
			timer = setTimeout(tick, 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds()));
		};
		tick();
		return () => clearTimeout(timer);
	});

	// --- battery: memo over status and percent, animated(color, motion::NORMAL) ---
	const batteryTarget = () => (charging ? GREEN : percent <= 15 ? RED : TEXT);
	const batteryColor = new Animated(untrack(batteryTarget), UNIT);
	$effect(() => batteryColor.set(batteryTarget(), motion.NORMAL));
	let color = $derived(css(batteryColor.value));

	// --- title: keyed(title, ..) with .enter(opacity 0, SLOW) and .exit(opacity 0, FAST) ---
	type Shown = { key: number; text: string; opacity: Animated; right: number | null };
	let shown = $state<Shown[]>([]);
	let nextKey = 0;
	const elements = new Map<number, HTMLElement>();
	let panel: HTMLElement | undefined = $state();

	function register(node: HTMLElement, key: number) {
		elements.set(key, node);
		return { destroy: () => elements.delete(key) };
	}

	$effect(() => {
		const text = title;
		untrack(() => {
			// The old title leaves: no room in the layout from now on, drawn where
			// it was (the panel is anchored right, so: its distance to the right edge).
			for (const s of shown) {
				if (s.right !== null) continue;
				const el = elements.get(s.key);
				s.right = panel && el ? panel.offsetWidth - (el.offsetLeft + el.offsetWidth) : 0;
				s.opacity.set([0], motion.FAST, () => (shown = shown.filter((x) => x !== s)));
			}
			if (text !== null) {
				const opacity = new Animated([0], UNIT);
				opacity.set([1], motion.SLOW);
				shown.push({ key: nextKey++, text, opacity, right: null });
			}
		});
	});

	// --- right panel: .width(fit().animate(motion::NORMAL)).justify(Justify::End).clip() ---
	let content: HTMLElement | undefined = $state();
	const panelWidth = new Animated([0], PX);
	let measured = $state(false);
	onMount(() => {
		if (!content) return;
		const observer = new ResizeObserver(() => {
			// Layout pixels (unaffected by the small-screen scale) + padding (10, 0).
			const width = content!.offsetWidth + 20;
			if (!measured) {
				panelWidth.jump([width]); // the first layout shows the size at once
				measured = true;
			} else {
				panelWidth.set([width], motion.NORMAL);
			}
		});
		observer.observe(content);
		return () => observer.disconnect();
	});

	function addWorkspace() {
		const id = Math.max(0, ...workspaces.map((w) => w.id)) + 1;
		if (id > 8) workspaces = workspaces.filter((w) => w.id <= 2);
		else workspaces = [...workspaces, { id, fullscreen: false }];
		if (!workspaces.some((w) => w.id === active)) active = 1;
	}
	function nextWorkspace() {
		const i = workspaces.findIndex((w) => w.id === active);
		active = workspaces[(i + 1) % workspaces.length].id;
	}
</script>

<div class="demo">
	<div class="screen" aria-label="Preview of the example bar">
		<div class="bar">
			<!-- Left: flush with the screen's top-left corner. -->
			<div class="col left">
				<div class="row">
					<div class="panel br">
						<div class="row gap4">
							{#each workspaces as ws (ws.id)}
								<BarPill
									id={ws.id}
									active={active === ws.id}
									fullscreen={ws.fullscreen}
									onclick={() => (active = ws.id)}
								/>
							{/each}
						</div>
					</div>
					<span class="fillet tl"></span>
				</div>
				<span class="fillet tl"></span>
			</div>

			<!-- Centre: the clock. -->
			<div class="row center">
				<span class="fillet tr"></span>
				<div class="panel b clock">{clock}</div>
				<span class="fillet tl"></span>
			</div>

			<!-- Right: flush with the top-right corner; glides to its content width. -->
			<div class="col right">
				<div class="row">
					<span class="fillet tr"></span>
					<div class="panel bl clip" bind:this={panel} style:width={measured ? `${panelWidth.value[0]}px` : undefined}>
						{#each shown.filter((s) => s.right !== null) as s (s.key)}
							<span class="title leaving" style:right="{s.right}px" style:opacity={s.opacity.value[0]}
								>{s.text}</span
							>
						{/each}
						<div class="content" bind:this={content}>
							{#each shown.filter((s) => s.right === null) as s (s.key)}
								<span class="title" use:register={s.key} style:opacity={s.opacity.value[0]}>{s.text}</span>
							{/each}
							<span class="battery">
								<span class="gauge-row">
									<span class="gauge" style:--c={color}>
										<span class="fill" style:width="{percent}%"></span>
									</span>
									<span class="nub" style:background={color}></span>
								</span>
								<span class="pct">{percent}%</span>
							</span>
						</div>
					</div>
				</div>
				<span class="fillet tr"></span>
			</div>
		</div>
	</div>

	<div class="controls">
		<div class="control">
			<button onclick={nextWorkspace}>Switch workspace</button>
			<code>.width((move || ..).spring())</code>
		</div>
		<div class="control">
			<button onclick={addWorkspace}>Add workspace</button>
			<code>each(here, |w| w.id, ..)</code>
		</div>
		<div class="control">
			<button onclick={() => (titleIndex = (titleIndex + 1) % titles.length)}>Focus next window</button>
			<code>keyed(title, ..).enter(..).exit(..)</code>
		</div>
		<div class="control">
			<button onclick={() => (charging = !charging)}>{charging ? 'Unplug' : 'Plug in'} charger</button>
			<code>animated(color, motion::NORMAL)</code>
		</div>
		<label class="control range">
			<input type="range" min="1" max="100" bind:value={percent} aria-label="Battery charge" />
			<code>pct(percent.get())</code>
		</label>
	</div>
</div>

<style>
	.demo {
		--bar-base: #1e1e2e;
		--bar-text: #cdd6f4;
		--bar-subtext: #a6adc8;
		--r: 14px;
		display: grid;
		gap: 1rem;
	}
	.screen {
		position: relative;
		height: 132px;
		border-radius: var(--sh-radius);
		overflow: hidden;
		background:
            radial-gradient(100% 160% at 50% -15%, #91a9be, transparent 100%),
            radial-gradient(90% 140% at 0% 100%, #39465b, transparent 100%),
            linear-gradient(180deg, #667b92, #303949);

box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.12);

box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.12);
		border: 1px solid var(--sh-line);
		font-family: 'Violet Sans', sans-serif;
		font-weight: 400;
	}
	/* zstack().align(Align::Start): three groups overlaid on one surface. */
	.bar {
		position: absolute;
		inset: 0;
		color: var(--bar-text);
	}
	.row {
		display: flex;
		align-items: flex-start;
	}
	.row.gap4 {
		align-items: center;
		gap: 4px;
	}
	.col {
		position: absolute;
		top: 0;
		display: flex;
		flex-direction: column;
	}
	.col.left {
		left: 0;
		align-items: flex-start;
	}
	.col.right {
		right: 0;
		align-items: flex-end;
	}
	.center {
		position: absolute;
		top: 0;
		left: 50%;
		transform: translateX(-50%);
	}

	/* panel(): row().height(32).padding((10, 0)).gap(8).align(Center).background(BASE) */
	.panel {
		position: relative;
		box-sizing: border-box;
		height: 32px;
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 0 10px;
		background: var(--bar-base);
		white-space: nowrap;
		flex: none;
	}
	.panel.br {
		border-bottom-right-radius: var(--r);
	}
	.panel.bl {
		border-bottom-left-radius: var(--r);
	}
	.panel.b {
		border-radius: 0 0 var(--r) var(--r);
		padding: 0 16px;
	}
	/* .justify(Justify::End).clip(): overflow sticks out (and is cut) on the left. */
	.panel.clip {
		justify-content: flex-end;
		overflow: hidden;
	}
	.content {
		display: flex;
		align-items: center;
		gap: 8px;
		flex: none;
		width: max-content;
	}

	/* fillet(corner, R): a square minus a quarter circle at the opposite corner. */
	.fillet {
		width: var(--r);
		height: var(--r);
		flex: none;
		background: var(--bar-base);
	}
	.fillet.tl {
		mask: radial-gradient(circle at 100% 100%, transparent calc(var(--r) - 0.5px), #000 var(--r));
	}
	.fillet.tr {
		mask: radial-gradient(circle at 0 100%, transparent calc(var(--r) - 0.5px), #000 var(--r));
	}

	.clock {
		font-size: 13px;
		font-variant-numeric: tabular-nums;
	}
	.title {
		font-size: 12px;
		color: var(--bar-subtext);
	}
	/* Leaving: out of the layout, drawn where it was, no input. */
	.title.leaving {
		position: absolute;
		top: 0;
		bottom: 0;
		display: flex;
		align-items: center;
		pointer-events: none;
	}

	/* battery(): row().gap(6) [ row().gap(1) [gauge, nub], text ] */
	.battery {
		display: flex;
		align-items: center;
		gap: 6px;
	}
	.gauge-row {
		display: flex;
		align-items: center;
		gap: 1px;
	}
	/* row().size(22, 12).padding(2).radius(3).border(1.5, color): the border is drawn inside the box. */
	.gauge {
		box-sizing: border-box;
		display: flex;
		width: 22px;
		height: 12px;
		padding: 2px;
		border-radius: 3px;
		box-shadow: inset 0 0 0 1.5px var(--c);
	}
	/* rect().width(pct(percent)).radius(1): the width jumps; only the color animates. */
	.fill {
		height: 100%;
		border-radius: 1px;
		background: var(--c);
	}
	.nub {
		width: 2px;
		height: 5px;
		border-radius: 1px;
	}
	.pct {
		font-size: 12px;
		color: var(--bar-subtext);
		font-variant-numeric: tabular-nums;
	}

	.controls {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem 1rem;
	}
	.control {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		font-size: 0.8rem;
	}
	.control button {
		font: inherit;
		font-weight: 600;
		font-size: 0.85rem;
		padding: 0.35rem 0.8rem;
		border-radius: 999px;
		border: 1px solid var(--sh-line);
		background: var(--sh-raised);
		color: var(--sh-ink);
		cursor: pointer;
		transition: border-color 0.15s;
	}
	.control button:hover {
		border-color: var(--sh-accent);
	}
	.control code {
		color: var(--sh-muted);
		font-size: 0.72rem;
		font-family: var(--sl-font-mono);
	}
	.range input {
		accent-color: var(--sh-accent);
		height: 1.9rem;
	}

	/* The bar is laid out at its real pixel size; small screens see it scaled. */
	@media (max-width: 40rem) {
		.bar {
			inset: 0 auto auto 0;
			width: calc(100% / 0.78);
			height: calc(100% / 0.78);
			transform: scale(0.78);
			transform-origin: 0 0;
		}
	}
</style>
