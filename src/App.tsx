import { invoke, isTauri } from '@tauri-apps/api/core';
import { useEffect, useRef, useState } from 'react';
import {
  english, languageChoice, languageNames, loadMessages, readLanguage, storeLanguage,
  type Language, type Messages,
} from './i18n';

const scenarios = [
  'successful', 'failed', 'alreadySaved', 'connectorOff', 'background',
  'vaultLocked', 'passwordChanged', 'unconfirmedChange',
] as const;
const languages = Object.keys(languageNames) as Language[];

type Scenario = (typeof scenarios)[number];
type Offer = { kind: 'save' | 'update'; origin: string; account: string };
type Status = 'idle' | 'desktopOnly' | 'offerReady' | 'noOffer' | 'runError' | 'completed' | 'dismissed';

function LatchMark() {
  return <svg aria-hidden="true" viewBox="0 0 32 32" width="34" height="34" fill="currentColor">
    <path d="M2 7H20L26 12L21 16H17L12 12H2Z M30 25H12L6 20L11 16H15L20 20H30Z" />
  </svg>;
}

export function App() {
  const [{ language, t }, setLanguage] = useState<{ language: Language; t: Messages }>({ language: 'en', t: english });
  const [suggested, setSuggested] = useState<Language | null>(null);
  const [languageError, setLanguageError] = useState(false);
  const [switching, setSwitching] = useState(false);
  const requestedLoad = useRef(0);

  const [scenario, setScenario] = useState<Scenario>('successful');
  const [offer, setOffer] = useState<Offer | null>(null);
  const [pending, setPending] = useState(false);
  const [status, setStatus] = useState<Status>('idle');
  const dialog = useRef<HTMLDialogElement>(null);
  const requestButton = useRef<HTMLButtonElement>(null);
  const updating = offer?.kind === 'update';

  useEffect(() => {
    let alive = true;
    const revision = requestedLoad.current;
    const saved = readLanguage();
    if (saved && saved !== 'en') {
      void loadMessages(saved).then((messages) => {
        if (alive && revision === requestedLoad.current) setLanguage({ language: saved, t: messages });
      }).catch(() => {
        if (alive && revision === requestedLoad.current) setLanguageError(true);
      });
    } else if (!saved && isTauri()) {
      void invoke<unknown>('startup_locale').then((value) => {
        const chosen = languageChoice(value);
        if (alive && revision === requestedLoad.current && chosen && chosen !== 'en') setSuggested(chosen);
      }).catch(() => { /* English is always available. */ });
    }
    return () => { alive = false; };
  }, []);

  useEffect(() => {
    document.documentElement.lang = language;
  }, [language]);

  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    if (offer && !node.open) node.showModal();
    if (!offer && node.open) node.close();
  }, [offer]);

  async function chooseLanguage(choice: Language) {
    const revision = ++requestedLoad.current;
    setSwitching(true);
    setLanguageError(false);
    try {
      const messages = await loadMessages(choice);
      if (revision !== requestedLoad.current) return;
      setLanguage({ language: choice, t: messages });
      setSuggested(null);
      storeLanguage(choice);
    } catch {
      if (revision === requestedLoad.current) setLanguageError(true);
    } finally {
      if (revision === requestedLoad.current) setSwitching(false);
    }
  }

  async function preview() {
    if (pending || offer) return;
    if (!isTauri()) {
      setStatus('desktopOnly');
      return;
    }
    setPending(true);
    try {
      const result = await invoke<Offer | null>('run_fixture', { scenario });
      setOffer(result);
      setStatus(result ? 'offerReady' : 'noOffer');
    } catch {
      setStatus('runError');
    } finally {
      setPending(false);
    }
  }

  function dismiss(confirm: boolean) {
    setOffer(null);
    setStatus(confirm ? 'completed' : 'dismissed');
  }

  return <main className="shell">
    <header className="bar"><span className="brand"><LatchMark /><strong>Latchwell</strong></span><span className="label">{t.appMode}</span></header>
    <section className="main">
      <p className="label accent">{t.section}</p>
      <h1>{t.headline}</h1>
      <p className="lede">{t.intro}</p>
      {suggested && <section className="locale-suggestion" aria-labelledby="locale-suggestion-label">
        <p id="locale-suggestion-label">{t.windowsSuggestion} <strong lang={suggested}>{languageNames[suggested]}</strong></p>
        <div><button className="primary" disabled={switching} onClick={() => void chooseLanguage(suggested)}>{t.useSuggested}</button>
          <button disabled={switching} onClick={() => void chooseLanguage('en')}>{t.keepEnglish}</button></div>
      </section>}
      <div className="panel">
        <label htmlFor="scenario">{t.scenarioLabel}</label>
        <select id="scenario" value={scenario} disabled={pending} onChange={(event) => {
          const value = event.currentTarget.value;
          const match = scenarios.find((key) => key === value);
          if (match) setScenario(match);
        }}>{scenarios.map((key) => <option key={key} value={key}>{t[key]}</option>)}</select>
        <button ref={requestButton} className="primary" disabled={pending} onClick={() => void preview()}>{t.run}</button>
        <p className="status" role="status">{t[status]}</p>
      </div>
      <p className="foot">{t.privacy}</p>
      <details className="language-settings">
        <summary>{t.settings}</summary>
        <label htmlFor="app-language">{t.languageLabel}</label>
        <select id="app-language" value={language} disabled={switching} onChange={(event) => {
          const choice = languageChoice(event.currentTarget.value);
          if (choice) void chooseLanguage(choice);
        }}>{languages.map((key) => <option key={key} value={key} lang={key}>{languageNames[key]}</option>)}</select>
      </details>
      {languageError && <p className="status" role="alert">{t.loadError}</p>}
    </section>
    <dialog ref={dialog} aria-labelledby="save-title" aria-describedby="save-description"
      onCancel={(event) => { event.preventDefault(); dismiss(false); }}
      onClose={() => requestButton.current?.focus()}>
      {offer && <div className="dialog-body">
        <p className="label accent">{t.fictional}</p>
        <h2 id="save-title">{updating ? t.updateTitle : t.saveTitle}</h2>
        <dl><div><dt>{t.website}</dt><dd className="origin">{offer.origin}</dd></div>
          <div><dt>{t.account}</dt><dd>{offer.account}</dd></div></dl>
        <p id="save-description">{updating ? t.updateNote : t.saveNote} {t.previewNote}</p>
        <div className="actions"><button onClick={() => dismiss(false)}>{t.cancel}</button>
          <button className="primary" onClick={() => dismiss(true)}>{updating ? t.update : t.save}</button></div>
      </div>}
    </dialog>
  </main>;
}
