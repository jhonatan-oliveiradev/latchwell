import assert from 'node:assert/strict';
import test from 'node:test';
import { english, languageNames, languageChoice, loadMessages, readLanguage, storeLanguage } from '../src/i18n.ts';

test('has English, Brazilian Portuguese and Spanish with matching message keys', async () => {
  const keys = Object.keys(english).sort();
  for (const lang of ['en', 'pt-BR', 'es']) {
    const msgs = await loadMessages(lang);
    assert.deepEqual(Object.keys(msgs).sort(), keys);
    assert.ok(Object.values(msgs).every(v => typeof v === 'string' && v.length > 0));
  }
  assert.equal((await loadMessages('pt-BR')).saveTitle, 'Salvar este login?');
  assert.equal((await loadMessages('es')).updateTitle, '¿Actualizar la contraseña guardada?');
  assert.equal(english.updateTitle, 'Update saved password?');
});

test('uses Português as the display label while retaining the pt-BR locale', () => {
  assert.equal(languageNames['pt-BR'], 'Português');
});

test('unsupported values are rejected rather than used as a translation path', () => {
  for (const value of ['pt', 'es-MX', 'fr', '../config', null]) assert.equal(languageChoice(value), null);
  assert.equal(languageChoice('pt-BR'), 'pt-BR');
});

test('only a supported explicit choice is persisted, and unavailable storage fails closed', () => {
  const values = new Map();
  const mock = { getItem: k => values.get(k) ?? null, setItem: (k, v) => values.set(k, v) };
  assert.equal(readLanguage(mock), null);
  storeLanguage('es', mock);
  assert.equal(readLanguage(mock), 'es');
  assert.deepEqual([...values.entries()], [['latchwell.language.v1', 'es']]);
  const blocked = { getItem() { throw Error('denied'); }, setItem() { throw Error('denied'); } };
  assert.equal(readLanguage(blocked), null);
  assert.doesNotThrow(() => storeLanguage('en', blocked));
});
