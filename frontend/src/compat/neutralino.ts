import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';

export interface ExecutionResult {
	stdOut: string;
	stdErr: string;
	exitCode: number;
}

const eventTarget = new EventTarget();

function rustResult(result: { std_out: string; std_err: string; exit_code: number }): ExecutionResult {
	return {
		stdOut: result.std_out,
		stdErr: result.std_err,
		exitCode: result.exit_code,
	};
}

export const events = {
	on(name: string, handler: (event: CustomEvent) => void) {
		eventTarget.addEventListener(name, handler as EventListener);
	},
	off(name: string, handler: (event: CustomEvent) => void) {
		eventTarget.removeEventListener(name, handler as EventListener);
	},
	broadcast(name: string, detail?: unknown) {
		eventTarget.dispatchEvent(new CustomEvent(name, { detail }));
	},
};

export const filesystem = {
	async readFile(path: string) {
		return invoke<string>('read_text_file', { path });
	},
	async writeFile(path: string, contents: string) {
		await invoke('write_text_file', { path, contents });
	},
	async createDirectory(path: string) {
		await invoke('create_directory', { path });
	},
	async readBinaryFile(path: string) {
		const base64 = await invoke<string>('read_binary_file', { path });
		return Uint8Array.from(atob(base64), (char) => char.charCodeAt(0));
	},
	async writeBinaryFile(path: string, data: ArrayBuffer) {
		const bytes = new Uint8Array(data);
		let binary = '';
		for (const byte of bytes) binary += String.fromCharCode(byte);
		await invoke('write_binary_file', { path, contents: btoa(binary) });
	},
	async getStats(path: string) {
		return invoke<{ createdAt: number; modifiedAt: number; isFile: boolean; isDirectory: boolean }>('get_stats', {
			path,
		});
	},
	async createWatcher() {
		return 1;
	},
	async removeWatcher() {},
};

export const os = {
	async execCommand(command: string, options: { background?: boolean; cwd?: string } = {}) {
		const result = await invoke<{ std_out: string; std_err: string; exit_code: number }>('execute_command', {
			command: '/bin/sh',
			args: ['-c', command],
			cwd: options.cwd,
			background: options.background,
		});
		return rustResult(result);
	},
	async spawnProcess(command: string, options: { cwd?: string; envs?: Record<string, string> } = {}) {
		const id = crypto.randomUUID();
		const result = await invoke<{ std_out: string; std_err: string; exit_code: number }>('execute_command', {
			command: '/bin/sh',
			args: ['-c', command],
			cwd: options.cwd,
			background: false,
		});
		return { id, pid: result.exit_code, stdOut: result.std_out, stdErr: result.std_err };
	},
	async updateSpawnedProcess() {},
	async getEnv(name: string) {
		return invoke<string | null>('get_environment_value', { name });
	},
	async open(url: string) {
		await invoke('open_url', { url });
	},
	async showMessageBox(title: string, text: string) {
		await invoke('show_message_box', { title, text });
	},
	async showNotification(title: string, message: string) {
		await invoke('show_notification', { title, message });
	},
};

export const app = {
	async exit(code = 0) {
		await invoke('exit_app', { code });
	},
	async writeProcessOutput() {},
	async readProcessInput() {},
};

export const window = {
	async show() {
		await getCurrentWindow().show();
	},
	async hide() {
		await getCurrentWindow().hide();
	},
	async setTitle(title: string) {
		await getCurrentWindow().setTitle(title);
	},
	async getPosition() {
		return getCurrentWindow().outerPosition();
	},
};

export const clipboard = {
	async readText() {
		return invoke<string>('read_clipboard');
	},
	async writeText(text: string) {
		await invoke('write_clipboard', { text });
	},
};

export const computer = {
	async getRamInfo() {
		return { total: 0, available: 0 };
	},
};

export const storage = {
	async setData(key: string, value: unknown) {
		localStorage.setItem(key, JSON.stringify(value));
	},
	async getData(key: string) {
		const value = localStorage.getItem(key);
		return value === null ? null : JSON.parse(value);
	},
};

export const server = {
	async mount() {},
};

export const Icon = {};
export enum MessageBoxChoice {
	OK = 1,
	YES = 2,
	NO = 3,
	CANCEL = 4,
}

export function init() {
	const params = new URLSearchParams(globalThis.location.search);
	Object.assign(globalThis, {
		NL_OS: 'Darwin',
		NL_PID: 0,
		NL_PORT: globalThis.location.port || '5173',
		NL_PATH: '/',
		NL_ARGS: [...params.entries()].map(([key, value]) => `--${key}=${value}`),
	});
	eventTarget.dispatchEvent(new CustomEvent('ready'));
}
