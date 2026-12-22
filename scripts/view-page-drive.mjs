// Drives headless Chrome over the DevTools protocol for scripts/check-view-page.sh:
// opens the URL, waits for the page's verdict in #result, prints the bench lines and
// the console errors, writes a screenshot. Real time, no visible window.
// Usage: node view-page-drive.mjs <chrome> <url> <screenshot.png> [--full]
// Exit 0: VIEW-OK. 1: VIEW-FAIL, a JS error, or no verdict in 90 s.
import { spawn } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const [chrome, url, shot, flag] = process.argv.slice(2);
const profile = mkdtempSync(join(tmpdir(), 'view-page-'));
const proc = spawn(chrome, [
  '--headless=new', '--use-angle=swiftshader', '--enable-unsafe-swiftshader', '--no-first-run', '--autoplay-policy=no-user-gesture-required', '--remote-debugging-port=0',
  `--user-data-dir=${profile}`, '--window-size=1000,800', 'about:blank',
], { stdio: ['ignore', 'ignore', 'pipe'] });

const done = (code) => {
  proc.kill();
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 5 }); } catch { /* Chrome still closing */ }
  process.exit(code);
};
setTimeout(() => { console.log('(no verdict in 90 s)'); done(1); }, 90000).unref();

const wsUrl = await new Promise((resolve) => {
  let buf = '';
  proc.stderr.on('data', (d) => {
    buf += d;
    const m = buf.match(/DevTools listening on (ws:\/\/\S+)/);
    if (m) resolve(m[1]);
  });
});
const port = new URL(wsUrl).port;
const target = await (await fetch(`http://127.0.0.1:${port}/json/new?about:blank`, { method: 'PUT' })).json();
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => { ws.onopen = r; });
// Chrome dying must fail the check, not empty the event loop and exit 0.
ws.onclose = () => { console.log('chrome closed the connection'); done(1); };
let id = 0;
const pending = new Map();
const problems = [];
ws.onmessage = (m) => {
  const d = JSON.parse(m.data);
  if (d.id && pending.has(d.id)) { pending.get(d.id)(d); pending.delete(d.id); return; }
  if (d.method === 'Runtime.exceptionThrown') problems.push(d.params.exceptionDetails.exception?.description || d.params.exceptionDetails.text);
  if (d.method === 'Runtime.consoleAPICalled' && d.params.type === 'error') problems.push(d.params.args.map((a) => a.value ?? a.description).join(' '));
};
const send = (method, params = {}) => new Promise((resolve) => {
  const i = ++id; pending.set(i, resolve); ws.send(JSON.stringify({ id: i, method, params }));
});
await send('Runtime.enable');
await send('Page.enable');
await send('Page.navigate', { url });
const text = async (sel) => (await send('Runtime.evaluate', {
  expression: `document.getElementById('${sel}')?.textContent ?? ''`, returnByValue: true,
})).result.result.value;
let verdict = '';
for (let i = 0; i < 900; i++) {
  verdict = await text('result');
  if (/^VIEW-(OK|FAIL)/.test(verdict)) break;
  await new Promise((r) => setTimeout(r, 100));
}
const bench = await text('bench');
if (bench) console.log(bench);
let png = await send('Page.captureScreenshot', flag === '--full' ? { format: 'png', captureBeyondViewport: true } : { format: 'png' });
if (png.error && flag === '--full') {
  // A gallery of thousands of sprites can outgrow Chrome's full-page capture.
  console.log(`(full-page shot: ${png.error.message}; taking the viewport instead)`);
  png = await send('Page.captureScreenshot', { format: 'png' });
}
if (png.error) { console.log(`screenshot failed: ${png.error.message}`); done(1); }
writeFileSync(shot, Buffer.from(png.result.data, 'base64'));
for (const p of problems) console.log(`console: ${p}`);
if (verdict === 'VIEW-OK' && problems.length === 0) { console.log('VIEW-OK'); done(0); }
console.log(verdict || '(no verdict)');
done(1);
