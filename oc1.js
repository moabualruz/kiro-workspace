// oc.js
const { spawn } = require('child_process');

process.on('SIGINT', () => {
    // Intentionally do nothing
});

const child = spawn('opencode', {
    stdio: 'inherit',
    windowsHide: false
});
