// @ts-check
import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import svelte from '@astrojs/svelte';
import shellousContent from './src/plugins/markdown-shellous.mjs';

const repo = 'https://github.com/shellous/shellous';

export default defineConfig({
	site: 'https://shellous.github.io',
	trailingSlash: 'ignore',
	integrations: [
		svelte(),
		// Fills version numbers, example sources, tables and snippets from the
		// shellous source (see README.md, "Content from shellous").
		shellousContent(),
		starlight({
			title: 'shellous',
			description:
				'A framework for building Wayland shells in Rust: bars, panels, launchers and overlays.',
			logo: { src: './src/assets/shellous-github.svg', alt: '' },
			favicon: '/favicon.svg',
			customCss: ['./src/styles/fonts.css', './src/styles/theme.css'],
			social: [{ icon: 'github', label: 'GitHub', href: repo }],
			editLink: { baseUrl: 'https://github.com/shellous/shellous.github.io/edit/main/' },
			lastUpdated: false,
			credits: false,
			expressiveCode: {
				themes: ['github-dark-default', 'github-light-default'],
				styleOverrides: {
					borderRadius: '0.5rem',
					borderColor: 'var(--sl-color-hairline)',
					codeBackground: 'var(--sl-color-gray-6)',
					frames: { shadowColor: 'transparent', editorTabBarBackground: 'var(--sl-color-gray-6)', terminalTitlebarBackground: 'var(--sl-color-gray-6)', terminalBackground: 'var(--sl-color-gray-6)' },
					codeFontFamily: 'var(--__sl-font-mono)',
					uiFontFamily: 'var(--__sl-font)',
				},
			},
			head: [
				{
					tag: 'link',
					attrs: {
						rel: 'preload',
						href: '/fonts/VioletSans-Regular.woff2',
						as: 'font',
						type: 'font/woff2',
						crossorigin: '',
					},
				},
			],
			sidebar: [
				{
					label: 'Start here',
					items: ['start/introduction', 'start/installation', 'start/quick-start'],
				},
				{
					label: 'Core concepts',
					items: ['concepts/app', 'concepts/surfaces'],
				},
				{
					label: 'UI composition',
					items: ['ui/views', 'ui/layout', 'ui/styling', 'ui/dynamic', 'ui/input', 'ui/images'],
				},
				{
					label: 'Reactivity',
					items: [
						'reactivity/signals',
						'reactivity/memos-effects',
						'reactivity/props',
						'reactivity/ownership',
						'reactivity/tasks',
						'reactivity/timers',
					],
				},
				{
					label: 'Animation',
					items: ['animation/transitions', 'animation/enter-exit'],
				},
				{
					label: 'Services',
					items: ['services/overview', 'services/compositor', 'services/battery', 'services/clipboard'],
				},
				{
					label: 'IPC & actions',
					items: ['ipc/actions', 'ipc/cli', 'ipc/protocol'],
				},
				{
					label: 'Architecture',
					items: [
						'architecture/overview',
						'architecture/rendering',
						'architecture/wayland',
						'architecture/text-and-images',
					],
				},
				{
					label: 'Examples',
					items: ['examples/bar', 'examples/wallpaper', 'examples/clipboard', 'examples/recipes'],
				},
				{
					label: 'Reference',
					items: [
						'reference/api',
						{ label: 'Cheatsheet', link: '/cheatsheet/' },
						{ label: 'Rustdoc on docs.rs', link: 'https://docs.rs/shellous', badge: '↗' },
					],
				},
			],
		}),
	],
});
