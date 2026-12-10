import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import test from 'node:test';

const read = path => readFileSync(new URL(path, import.meta.url));

test('the preview ships its UI and semantic monospace fonts with no remote font permission', () => {
  const css = read('../src/styles.css').toString();
  const config = JSON.parse(read('../src-tauri/tauri.conf.json'));
  for (const family of ['Manrope', 'IBM Plex Mono']) {
    assert.match(css, new RegExp('@font-face\\s*\\{[^}]*font-family:\\s*"' + family + '"'));
  }
  const assets = Array.from(css.matchAll(/url\("([./a-z0-9-]+\.woff2)"\)/g), ([, path]) => path);
  assert.equal(assets.length, 2);
  assert.equal(new Set(assets).size, 2);
  for (const path of assets) {
    assert.equal(read('../src/' + path).subarray(0, 4).toString(), 'wOF2');
  }
  assert.equal(config.app.security.csp.split(';').map(x => x.trim()).find(x => x.startsWith('font-src')), "font-src 'self'");
});
