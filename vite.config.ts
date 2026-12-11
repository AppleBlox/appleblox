import { svelte } from '@sveltejs/vite-plugin-svelte';
import * as path from 'node:path';
import { defineConfig } from 'vite';
import checker from 'vite-plugin-checker';

// https://vitejs.dev/config/
export default defineConfig({
	root: path.resolve('./frontend'),
	// publicDir: path.resolve("./frontend/public"),
	plugins: [svelte(), checker({ typescript: true })],
	build: {
		target: ['safari12', 'safari13', 'safari14', 'safari15', 'safari16', 'safari17', 'safari18'],
		outDir: path.resolve('./frontend/dist'),
		rollupOptions: {
			input: {
				main: path.resolve('frontend', 'index.html'),
				bootstraper: path.resolve('frontend', 'bootstrapper.html'),
			},
		},
		sourcemap: 'inline',
	},
	resolve: {
		alias: {
			$lib: path.resolve('./frontend/src/lib'),
			'@': path.resolve('./frontend/src'),
			'@root': path.resolve('./'),
			'@neutralinojs/lib': path.resolve('./frontend/src/compat/neutralino.ts'),
		},
	},
	server: {
		host: 'localhost',
	},
	assetsInclude: ['**/*.icns'],
});
