<script lang="ts">
	// Rendered at build time only (no client directive): zero JavaScript.
	type Feature = { label: string; title: string; body: string; code: string; href: string };
	let { items }: { items: Feature[] } = $props();
</script>

<ul class="features">
	{#each items as item, i (item.title)}
		<li>
			<a href={item.href}>
				<span class="label">{String(i + 1).padStart(2, '0')} · {item.label}</span>
				<h3>{item.title}</h3>
				<p>{item.body}</p>
				<code>{item.code}</code>
			</a>
		</li>
	{/each}
</ul>

<style>
	.features {
		list-style: none;
		margin: 0;
		padding: 0;
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(100%, 19rem), 1fr));
		border-top: 1px solid var(--sh-line);
		border-left: 1px solid var(--sh-line);
	}
	li {
		border-right: 1px solid var(--sh-line);
		border-bottom: 1px solid var(--sh-line);
	}
	a {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		height: 100%;
		padding: 1.5rem 1.5rem 1.75rem;
		color: inherit;
		text-decoration: none;
		transition: background-color 0.2s;
	}
	a:hover {
		background: var(--sh-raised);
	}
	.label {
		font-size: 0.72rem;
		letter-spacing: 0.1em;
		text-transform: uppercase;
		color: var(--sh-muted);
		font-weight: 600;
	}
	h3 {
		margin: 0;
		font-size: 1.2rem;
		font-weight: 700;
		letter-spacing: -0.015em;
		color: var(--sh-ink);
	}
	p {
		margin: 0;
		color: var(--sl-color-gray-2);
		line-height: 1.6;
		flex: 1;
	}
	code {
		font-family: var(--sl-font-mono);
		font-size: 0.78rem;
		color: var(--sh-accent);
	}
</style>
