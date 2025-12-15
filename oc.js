"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
var child_process_1 = require("child_process");
process.on('SIGINT', function () {
    // Intentionally ignore Ctrl+C
});
process.on('SIGTERM', function () {
    // Optional: ignore termination signals as well
});
var child = (0, child_process_1.spawn)('opencode', process.argv.slice(2), {
    stdio: 'inherit',
    windowsHide: false
});
child.on('exit', function (code) {
    process.exit(code !== null && code !== void 0 ? code : 0);
});
