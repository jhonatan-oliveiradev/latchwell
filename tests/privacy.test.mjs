import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = (p) => readFileSync(new URL('../' + p, import.meta.url), 'utf8');
const json = (p) => JSON.parse(read(p));

test('the desktop fixture grants only fixture and locale commands to one local window', () => {
  const capability = json('src-tauri/capabilities/preview.json');
  assert.deepEqual(capability.windows, ['main']);
  assert.deepEqual(capability.permissions, ['allow-run-fixture', 'allow-startup-locale']);
  assert.equal(capability.remote, undefined);
  const conf = json('src-tauri/tauri.conf.json');
  assert.deepEqual(conf.app.security.capabilities, [capability.identifier]);
  assert.equal(conf.app.withGlobalTauri, false);
  assert.equal(conf.app.windows.length, 1);
  assert.equal(conf.app.windows[0].devtools, false);
  assert.equal(conf.build.devUrl, 'http://127.0.0.1:1420');
  assert.match(conf.app.security.csp, /default-src 'none'/);
  assert.match(conf.app.security.csp, /frame-src 'none'/);
  assert.match(conf.app.security.csp, /form-action 'none'/);
});

test('the fixture invoke bridge accepts only predefined scenario IDs', () => {
  const app = read('src-tauri/src/main.rs');
  assert.match(app, /fn run_fixture\(\s*window: tauri::WebviewWindow,\s*scenario: Fixture/);
  assert.match(app, /if window\.label\(\) != "main"/);
  assert.match(app, /generate_handler!\[run_fixture, startup_locale\]/);
  assert.doesNotMatch(app, /tauri_plugin_|\.plugin\(/);
  assert.match(app, /fn startup_locale\(window: tauri::WebviewWindow\)/);
  const ui = read('src/App.tsx');
  assert.match(ui, /invoke<Offer \| null>\('run_fixture', \{ scenario \}\)/);
  assert.doesNotMatch(ui, /getDisplayMedia|clipboard|fetch\(|WebSocket|localStorage|sessionStorage/);
});
