// A port of shellous-ui's animation stepper (crates/shellous-ui/src/anim.rs),
// so the browser demo moves exactly like the real bar: the same easing
// curves, the same spring integration (semi-implicit Euler, 1/240 s
// substeps, frames capped at 64 ms) and the same retargeting rules (springs
// keep their velocity, tweens restart from the current value).
import { untrack } from 'svelte';

export type Transition =
	| { tween: number; ease: (t: number) => number }
	| { spring: { stiffness: number; damping: number; mass: number } };

export const ease = {
	out: (t: number) => 1 - (1 - t) ** 3,
	inOut: (t: number) => (t < 0.5 ? 4 * t * t * t : 1 - (-2 * t + 2) ** 3 / 2),
};

/** `shellous::motion` presets. */
export const motion = {
	FAST: { tween: 120, ease: ease.out },
	NORMAL: { tween: 200, ease: ease.out },
	SLOW: { tween: 350, ease: ease.inOut },
} satisfies Record<string, Transition>;

/** `Spring::snappy()`, used by `.spring()`. */
export const SNAPPY: Transition = { spring: { stiffness: 500, damping: 42, mass: 1 } };

/** Arrival thresholds: pixels and unit values (opacity, color channels). */
export const PX = 0.1;
export const UNIT = 1 / 512;

const MAX_STEP = 0.064;
const SUBSTEP = 1 / 240;

const reduceMotion = typeof matchMedia !== 'undefined' && matchMedia('(prefers-reduced-motion: reduce)').matches;

const running = new Set<Animated>();
let frame = 0;

function loop(now: number) {
	for (const a of running) if (a.step(now)) running.delete(a);
	frame = running.size ? requestAnimationFrame(loop) : 0;
}

/** One animated prop: up to four numbers (a length, an opacity, a color). */
export class Animated {
	value = $state<number[]>([]);
	#from: number[];
	#to: number[];
	#velocity: number[];
	#transition: Transition = SNAPPY;
	#start: number | null = null;
	#last: number | null = null;
	#eps: number;
	#onDone: (() => void) | undefined;

	/** The first value applies at once, as in shellous. */
	constructor(initial: number[], eps = PX) {
		this.value = initial.slice();
		this.#from = initial.slice();
		this.#to = initial.slice();
		this.#velocity = initial.map(() => 0);
		this.#eps = eps;
	}

	/** Moves to `to` with `transition`, starting from where it is now. */
	set(to: number[], transition: Transition, onDone?: () => void) {
		untrack(() => {
			if (to.every((v, i) => v === this.#to[i])) return;
			this.#from = this.value.slice();
			this.#to = to.slice();
			this.#transition = transition;
			this.#start = this.#last = null;
			this.#onDone = onDone;
			if (reduceMotion) {
				this.#finish();
				running.delete(this);
				return;
			}
			running.add(this);
			if (!frame) frame = requestAnimationFrame(loop);
		});
	}

	/** Jumps to `to` without animating. */
	jump(to: number[]) {
		untrack(() => {
			this.#to = to.slice();
			running.delete(this);
			this.#finish();
		});
	}

	#finish() {
		this.value = this.#to.slice();
		this.#velocity = this.#to.map(() => 0);
		const done = this.#onDone;
		this.#onDone = undefined;
		done?.();
	}

	/** Advances to `now` (ms). True once arrived. */
	step(now: number): boolean {
		// The first step only records the start: motion begins on the next frame.
		const start = (this.#start ??= now);
		const value = this.value.slice();
		let done: boolean;
		const t = this.#transition;
		if ('tween' in t) {
			const p = t.tween === 0 ? 1 : (now - start) / t.tween;
			const e = t.ease(Math.min(Math.max(p, 0), 1));
			for (let i = 0; i < value.length; i++) value[i] = this.#from[i] + (this.#to[i] - this.#from[i]) * e;
			done = p >= 1;
		} else {
			const { stiffness, damping, mass } = t.spring;
			let remaining = Math.min((now - (this.#last ?? now)) / 1000, MAX_STEP);
			while (remaining > 0) {
				const h = Math.min(remaining, SUBSTEP);
				for (let i = 0; i < value.length; i++) {
					const force = -stiffness * (value[i] - this.#to[i]) - damping * this.#velocity[i];
					this.#velocity[i] += (force / mass) * h;
					value[i] += this.#velocity[i] * h;
				}
				remaining -= h;
			}
			const eps = this.#eps;
			done = value.every((v, i) => Math.abs(v - this.#to[i]) < eps && Math.abs(this.#velocity[i]) < eps * 10);
		}
		this.#last = now;
		if (done) this.#finish();
		else this.value = value;
		return done;
	}
}

/** `Rgba::hex(0xRRGGBBAA)` as channels in 0..1 (straight alpha, sRGB). */
export const rgba = (hex: number) => [(hex >>> 24) & 255, (hex >>> 16) & 255, (hex >>> 8) & 255, hex & 255].map((c) => c / 255);

export const css = ([r, g, b, a]: number[]) =>
	`rgb(${Math.round(r * 255)} ${Math.round(g * 255)} ${Math.round(b * 255)} / ${Math.min(Math.max(a, 0), 1)})`;
