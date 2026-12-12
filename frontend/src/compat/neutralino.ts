import { invoke, isTauri } from '@tauri-apps/api/core';
import { emit, listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { readText as readClipboardText, writeText as writeClipboardText } from '@tauri-apps/plugin-clipboard-manager';
import { open as openDialog, message as showDialogMessage } from '@tauri-apps/plugin-dialog';
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification';

export interface ExecutionResult {
	stdOut: string;
	stdErr: string;
	exitCode: number;
}

const eventTarget = new EventTarget();
const nativeListeners = new Map<string, Map<(event: CustomEvent) => void, Promise<UnlistenFn>>>();

function dispatchLocalEvent(name: string, detail?: unknown) {
	eventTarget.dispatchEvent(new CustomEvent(name, { detail }));
}

function rustResult(result: { std_out: string; std_err: string; exit_code: number }): ExecutionResult {
	return {
		stdOut: result.std_out,
		stdErr: result.std_err,
		exitCode: result.exit_code,
	};
}

export async function executeCommand(
	command: string,
	args: (string | number)[] = [],
	options: { background?: boolean; cwd?: string } = {}
): Promise<ExecutionResult> {
	const result = await invoke<{ std_out: string; std_err: string; exit_code: number }>('execute_command', {
		command,
		args: args.map(String),
		cwd: options.cwd,
		background: options.background,
	});
	return rustResult(result);
}

export async function spawnNativeProcess(
	command: string,
	args: (string | number)[] = [],
	options: { cwd?: string; envs?: Record<string, string> } = {}
): Promise<{ id: number; pid: number }> {
	return invoke<{ id: number; pid: number }>('spawn_process', {
		command,
		args: args.map(String),
		cwd: options.cwd,
		envs: options.envs,
	});
}

export function updateNativeProcess(processId: number, action: string, data?: string): Promise<void> {
	return invoke('update_spawned_process', { processId, action, data });
}

export const events = {
	on(name: string, handler: (event: CustomEvent) => void) {
		if (!isTauri() || name === 'ready') {
			eventTarget.addEventListener(name, handler as EventListener);
			return;
		}

		let handlers = nativeListeners.get(name);
		if (!handlers) {
			handlers = new Map();
			nativeListeners.set(name, handlers);
		}
		if (!handlers.has(handler)) {
			const subscription = listen(name, (event) => {
				handler(new CustomEvent(name, { detail: event.payload }));
			});
			void subscription.catch((error) => console.error(`Failed to subscribe to "${name}":`, error));
			handlers.set(handler, subscription);
		}
	},
	off(name: string, handler: (event: CustomEvent) => void) {
		if (!isTauri() || name === 'ready') {
			eventTarget.removeEventListener(name, handler as EventListener);
			return;
		}

		const handlers = nativeListeners.get(name);
		const unlisten = handlers?.get(handler);
		if (unlisten) {
			handlers?.delete(handler);
			void unlisten
				.then((stopListening) => stopListening())
				.catch((error) => console.error(`Failed to unsubscribe from "${name}":`, error));
			if (handlers?.size === 0) nativeListeners.delete(name);
		}
	},
	broadcast(name: string, detail?: unknown) {
		if (isTauri()) return emit(name, detail);
		dispatchLocalEvent(name, detail);
		return Promise.resolve();
	},
	dispatch(name: string, detail?: unknown) {
		return this.broadcast(name, detail);
	},
};

export const filesystem = {
	async readFile(path: string, options: { pos?: number; size?: number } = {}) {
		return invoke<string>('read_text_file', { path, pos: options.pos, size: options.size });
	},
	async writeFile(path: string, contents: string) {
		await invoke('write_text_file', { path, contents });
	},
	async appendFile(path: string, contents: string) {
		await invoke('append_text_file', { path, contents });
	},
	async createDirectory(path: string) {
		await invoke('create_directory', { path });
	},
	async copy(source: string, destination: string) {
		await invoke('copy_file', { source, destination });
	},
	async remove(path: string) {
		await invoke('remove_path', { path });
	},
	async readDirectory(path: string, options: { recursive?: boolean } = {}) {
		return invoke<{ entry: string; path: string; type: string }[]>('read_directory', {
			path,
			recursive: options.recursive,
		});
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
		return invoke<{
			createdAt: number;
			modifiedAt: number;
			isFile: boolean;
			isDirectory: boolean;
			size: number;
		}>('get_stats', { path });
	},
	async createWatcher(path: string) {
		return invoke<number>('create_watcher', { path });
	},
	async removeWatcher(id: number) {
		await invoke('remove_watcher', { watcherId: id });
	},
};

export const os = {
	async execCommand(command: string, options: { args?: (string | number)[]; background?: boolean; cwd?: string } = {}) {
		return executeCommand(command, options.args, options);
	},
	async spawnProcess(
		command: string,
		options: { args?: (string | number)[]; cwd?: string; envs?: Record<string, string> } = {}
	) {
		return spawnNativeProcess(command, options.args, options);
	},
	async updateSpawnedProcess(processId: number, action: string, data?: string) {
		await updateNativeProcess(processId, action, data);
	},
	async getEnv(name: string) {
		return invoke<string | null>('get_environment_value', { name });
	},
	async getPath(name: string) {
		return invoke<string>('get_system_path', { name });
	},
	async architecture() {
		return invoke<string>('get_runtime_architecture');
	},
	async name() {
		return invoke<string>('get_os_name');
	},
	async version() {
		return invoke<string>('get_os_version');
	},
	async showOpenDialog(
		title: string,
		options: {
			defaultPath?: string;
			filters?: { name: string; extensions: string[] }[];
			multiSelections?: boolean;
		} = {}
	) {
		const selected = await openDialog({
			title,
			defaultPath: options.defaultPath,
			filters: options.filters,
			multiple: options.multiSelections ?? false,
			fileAccessMode: 'scoped',
		});
		if (!selected) return [];
		return Array.isArray(selected) ? selected : [selected];
	},
	async showFolderDialog(title: string, options: { defaultPath?: string } = {}) {
		const selected = await openDialog({
			title,
			defaultPath: options.defaultPath,
			directory: true,
			multiple: false,
			fileAccessMode: 'scoped',
		});
		return Array.isArray(selected) ? (selected[0] ?? null) : selected;
	},
	async open(url: string) {
		await invoke('open_url', { url });
	},
	async showMessageBox(title: string, text: string) {
		await showDialogMessage(text, { title, kind: 'info', buttons: 'Ok' });
	},
	async showNotification(title: string, message: string) {
		if (!(await isPermissionGranted()) && (await requestPermission()) !== 'granted') {
			throw new Error('AppleBlox does not have permission to send notifications');
		}
		sendNotification({ title, body: message });
	},
};

export const app = {
	async getConfig() {
		return invoke<{ applicationId: string; version: string }>('get_app_config');
	},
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
		return readClipboardText();
	},
	async writeText(text: string) {
		await writeClipboardText(text);
	},
};

export const computer = {
	async getOSInfo() {
		return invoke<{ name: string; version: string }>('get_os_info');
	},
	async getCPUInfo() {
		return invoke<{ model: string; frequency: number; architecture: string; logicalThreads: number }>('get_cpu_info');
	},
	async getMemoryInfo() {
		return invoke<{
			physical: { total: number; available: number };
			virtual: { total: number; available: number };
		}>('get_memory_info');
	},
	async getDisplays() {
		return invoke<{ resolution: { width: number; height: number }; dpi: number }[]>('get_displays');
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
	async mount(prefix: string, path: string) {
		await invoke('mount_assets', { prefix, path });
	},
};

export const Icon = {};
export enum MessageBoxChoice {
	OK = 1,
	YES = 2,
	NO = 3,
	CANCEL = 4,
}

interface RuntimeInfo {
	os: string;
	pid: string;
	port: number;
	path: string;
	args: string[];
	arch: string;
	version: string;
	appId: string;
	appVersion: string;
	cwd: string;
	mode: string;
}

export function init() {
	if (!isTauri()) {
		Object.assign(globalThis, {
			NL_OS: navigator.platform.startsWith('Mac') ? 'Darwin' : navigator.platform,
			NL_PID: '0',
			NL_PORT: Number(globalThis.location.port) || 0,
			NL_PATH: globalThis.location.pathname,
			NL_ARGS: [],
			NL_ARCH: navigator.userAgent.includes(' arm64') ? 'arm64' : 'x64',
			NL_VERSION: 'Tauri',
			NL_APPID: 'ch.origaming.appleblox',
			NL_APPVERSION: '0.9.0',
			NL_CWD: '/',
		});
		setTimeout(() => dispatchLocalEvent('ready'), 0);
		return;
	}

	void invoke<RuntimeInfo>('get_runtime_info')
		.then((info) => {
			Object.assign(globalThis, {
				NL_OS: info.os,
				NL_PID: info.pid,
				NL_PORT: info.port,
				NL_PATH: info.path,
				NL_ARGS: info.args,
				NL_ARCH: info.arch,
				NL_VERSION: info.version,
				NL_APPID: info.appId,
				NL_APPVERSION: info.appVersion,
				NL_CWD: info.cwd,
				NL_MODE: info.mode,
			});
			dispatchLocalEvent('ready');
		})
		.catch((error) => {
			console.error('Failed to initialize the native runtime:', error);
			dispatchLocalEvent('runtimeError', error);
		});
}
