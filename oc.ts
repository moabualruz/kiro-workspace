import { spawn } from 'child_process';

process.on('SIGINT', () => {
    // Intentionally ignore Ctrl+C
});

process.on('SIGTERM', () => {
    // Optional: ignore termination signals as well
});

const child = spawn('opencode', process.argv.slice(2), {
    stdio: 'inherit',
    windowsHide: false
});

child.on('exit', (code) => {
    process.exit(code ?? 0);
});
