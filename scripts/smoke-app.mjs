import { spawn } from 'node:child_process';
import { resolve } from 'node:path';

const executable = process.argv[2];
if (!executable) throw new Error('Usage: node scripts/smoke-app.mjs <app executable>');

// Exit 42 is reserved for smoke readiness; a normal exit is not a pass.
const child = spawn(resolve(executable), ['--smoke-test'], { stdio: 'inherit' });
const timer = setTimeout(() => {
  console.error('Desktop shell did not report readiness within 60 seconds');
  process.exitCode = 1;
  child.kill('SIGKILL');
}, 60_000);
child.on('error', (error) => {
  console.error('Failed to launch desktop shell:', error);
  process.exitCode = 1;
});
child.on('close', (code, signal) => {
  clearTimeout(timer);
  if (code !== 42) {
    console.error(`Desktop shell exited with code ${code}, signal ${signal}`);
    process.exitCode = 1;
  } else if (!process.exitCode) {
    console.log('Desktop shell reported readiness');
  }
});
