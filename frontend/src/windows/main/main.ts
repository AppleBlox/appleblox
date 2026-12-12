// Init imports
import '@/theme.css';
import './app.css';

// Imports
import { events, init, MessageBoxChoice, app as neuApp, window as neuWindow, os, filesystem } from '@neutralinojs/lib';

const COMMAND_FILE = '/tmp/appleblox-bootstrap-command';
let lastCommandTimestamp = 0;

events.on('runtimeError', async (event) => {
	const error = event.detail;
	const message = error instanceof Error ? error.message : String(error);
	console.error('Failed to initialize the native runtime:', error);
	try {
		await os.showMessageBox('Startup Error', `Failed to initialize the native runtime: ${message}`);
	} catch (dialogError) {
		console.error('Failed to show the native runtime error dialog:', dialogError);
	}
	try {
		await neuApp.exit(1);
	} catch (exitError) {
		console.error('Failed to exit after a native runtime error:', exitError);
	}
});

events.on('ready', async () => {
	const modules = await Promise.all([
		import('./App.svelte'),
		import('./components/theme-input/theme'),
		import('./ts/roblox'),
		import('./ts/tools/rpc'),
		import('./ts/tools/shell'),
		import('./ts/utils'),
		import('./ts/utils/debug'),
		import('@/windows/main/ts/utils/logger'),
		import('./ts/utils/paths'),
		import('./ts/roblox/accounts'),
		import('./ts/window'),
		import('./ts/utils/bundled-icons'),
	]).catch(async (error) => {
		console.error('Failed to load AppleBlox:', error);
		try {
			const message = error instanceof Error ? error.message : String(error);
			await os.showMessageBox('Startup Error', `AppleBlox could not start: ${message}`);
		} catch (dialogError) {
			console.error('Failed to show the startup error dialog:', dialogError);
		}
		try {
			await neuApp.exit(1);
		} catch (exitError) {
			console.error('Failed to exit after a startup error:', exitError);
		}
		return null;
	});

	if (!modules) return;

	const [
		{ default: App },
		{ loadTheme },
		{ default: Roblox },
		{ RPCController },
		{ shell },
		{ getMode, sleep },
		{ logDebugInfo },
		{ default: Logger, initializeLogger },
		{ ensureDataDirs, initializeDataDirectory },
		{ migrateFromSingleAccount },
		{ focusWindow, setWindowVisibility },
		{ extractBundledIcons },
	] = modules;

	let isDeeplinkLaunch = false;
	let mainAppMounted = false;
	let isQuitting = false;

	async function handleBootstrapCommand(command: string) {
		const cmd = command.trim();
		Logger.info(`Bootstrap command received: ${cmd}`);

		try {
			switch (cmd) {
				case 'hide':
					await setWindowVisibility(false);
					Logger.info('Window hidden via bootstrap command');
					break;
				case 'show':
					await setWindowVisibility(true);
					await focusWindow();
					Logger.info('Window shown via bootstrap command');
					break;
				default:
					Logger.warn(`Unknown bootstrap command: ${cmd}`);
			}
		} catch (error) {
			Logger.error(`Error executing bootstrap command "${cmd}":`, error);
		}
	}

	async function pollBootstrapCommands() {
		try {
			// Check if command file exists and read it
			const stats = await filesystem.getStats(COMMAND_FILE);
			const modTime = stats.modifiedAt;

			// Only process if command file was modified since last check
			if (modTime > lastCommandTimestamp) {
				lastCommandTimestamp = modTime;
				const content = await filesystem.readFile(COMMAND_FILE);
				const command = content.trim();

				if (command) {
					await handleBootstrapCommand(command);
					// Clear the file after processing
					await filesystem.writeFile(COMMAND_FILE, '');
				}
			}
		} catch {}

		setTimeout(pollBootstrapCommands, 100);
	}

	async function quit() {
		if (isQuitting) return;
		isQuitting = true;

		Logger.info('Exiting app');

		try {
			await RPCController.stop();
		} catch (e) {
			Logger.warn('Error stopping RPC controller:', e);
		}

		try {
			await shell('pkill', ['-f', '_ablox'], { skipStderrCheck: true });
		} catch (e) {
			Logger.warn('Failed to pkill _ablox on quit:', e);
		}

		if (window.NL_ARGS.includes('--mode=browser')) {
			// Only write quit if the main app was potentially loaded
			try {
				neuApp.writeProcessOutput('quit');
			} catch (e) {
				Logger.warn("Failed to write 'quit' to process output:", e);
				await neuApp.exit(0);
			}
		}
		if (getMode() === 'dev') {
			await neuApp.exit(0);
		} else {
			shell(`osascript -e 'tell application id "ch.origaming.appleblox" to quit'`, [], { completeCommand: true });
		}
	}

	// Initialize data directory (must be done after init())
	initializeDataDirectory()
		.then(() => ensureDataDirs())
		.then(() => migrateFromSingleAccount())
		.catch((err) => {
			Logger.error('Failed to initialize data directory:', err);
		});

	// Initialize the logger as the first, non-blocking step.
	setTimeout(initializeLogger, 0);

	// Start polling for bootstrap commands
	setTimeout(pollBootstrapCommands, 100);

	// Extract bundled icons (non-blocking)
	setTimeout(async () => {
		try {
			await extractBundledIcons();
		} catch (e) {
			Logger.warn('Error extracting bundled icons:', e);
		}
	}, 0);

	// Make theme loading non-blocking
	setTimeout(async () => {
		try {
			await loadTheme();
		} catch (e) {
			Logger.warn('Error loading theme:', e);
		}
	}, 0);

	const deeplinkArg = window.NL_ARGS.find((arg) => arg.includes('--deeplink='));
	isDeeplinkLaunch = !!deeplinkArg;

	if (isDeeplinkLaunch && deeplinkArg) {
		Logger.info('Deeplink detected:', deeplinkArg);
		let url = deeplinkArg.slice(11);
		let deeplinkLogger = Logger.withContext('deeplink');
		try {
			Logger.info(`Deeplink: Initiating Roblox launch with URL: ${url}`);
			if (url === 'appleblox://launch') {
				url = 'roblox-player:';
			}
			setTimeout(async () => {
				try {
					// Initialize PathManager before launching (required since App.svelte doesn't mount)
					const { PathManager } = await import('./ts/roblox/path-manager');
					await PathManager.initialize();
					deeplinkLogger.info('PathManager initialized for deeplink launch');

					await Roblox.launch(
						(isConnected) => deeplinkLogger.info(`Roblox Connected: ${isConnected}`),
						(isLaunching) => deeplinkLogger.info(`Launching Roblox State: ${isLaunching}`),
						async (title, description, code, flagNames) => {},
						url,
						false
					);
					// AppleBlox will stay running in the background to manage Roblox process / RPC
					// Main UI never loaded.
				} catch (error) {
					const errorMessage = `Critical error during deeplink launch: ${error instanceof Error ? error.message : String(error)}`;
					Logger.error(`${errorMessage}`);
					try {
						await os.showMessageBox('Deeplink Launch Failed', errorMessage, MessageBoxChoice.OK);
					} catch (dialogError) {
						deeplinkLogger.error('Failed to show native error dialog for critical launch failure:', dialogError);
					}
					await neuApp.exit(1); // Exit if deeplink launch fails critically
				}
			}, 0);
		} catch (error) {
			const errorMessage = `Critical error during deeplink launch: ${error instanceof Error ? error.message : String(error)}`;
			Logger.error(`${errorMessage}`);
			try {
				await os.showMessageBox('Deeplink Launch Failed', errorMessage, MessageBoxChoice.OK);
			} catch (dialogError) {
				deeplinkLogger.error('Failed to show native error dialog for critical launch failure:', dialogError);
			}
			await neuApp.exit(1); // Exit if deeplink launch fails critically
		}
	} else {
		// No deeplink: Normal application startup
		Logger.info('No deeplink detected, loading main application UI.');

		// Make window showing non-blocking
		setTimeout(async () => {
			try {
				await neuWindow.show();
				if (getMode() === 'prod') {
					try {
						await focusWindow();
					} catch (e) {
						Logger.warn('Failed to focus main window:', e);
					}
				}
			} catch (e) {
				Logger.warn('Error showing window:', e);
			}
		}, 0);

		try {
			const appTarget = document.getElementById('app');
			if (appTarget) {
				new App({
					target: appTarget,
				});
				mainAppMounted = true;
				Logger.info('Main application UI mounted successfully.');
			} else {
				Logger.error('Fatal: #app element not found in index.html for Svelte app mounting.');
				setTimeout(async () => {
					try {
						await os.showMessageBox(
							'Startup Error',
							'Could not initialize the main application UI.',
							MessageBoxChoice.OK
						);
						await neuApp.exit(1);
					} catch (e) {
						Logger.error('Error showing startup error dialog:', e);
					}
				}, 0);
			}
		} catch (e) {
			Logger.error('Error mounting Svelte app:', e);
		}
	}

	// Make debug logging non-blocking
	try {
		Logger.info(`NeutralinoJS: Running at http://localhost:${window.NL_PORT}`);
		logDebugInfo();
	} catch (e) {
		Logger.warn('Error logging debug info:', e);
	}

	events.on('windowClose', () => {
		setTimeout(() => {
			quit();
		}, 0);
	});

	events.on('exitApp', () => {
		setTimeout(() => {
			quit();
		}, 0);
	});

	if (window.NL_ARGS.includes('--mode=browser')) {
		window.addEventListener('beforeunload', () => {
			if (mainAppMounted && !isQuitting) {
				setTimeout(() => {
					quit();
				}, 0);
			}
		});
	}
});

// Initialize NeutralinoJS
init();
