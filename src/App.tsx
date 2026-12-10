import { invoke, isTauri } from '@tauri-apps/api/core';
import { useEffect, useRef, useState } from 'react';

const scenarios = [
  ['successful', 'Successful sign-in'],
  ['failed', 'Failed sign-in'],
  ['alreadySaved', 'Already saved'],
  ['connectorOff', 'Integration off'],
  ['background', 'Background tab'],
  ['vaultLocked', 'Vault locked'],
  ['passwordChanged', 'Confirmed password change'],
  ['unconfirmedChange', 'Unconfirmed password change'],
] as const;

type Scenario = (typeof scenarios)[number][0];
type Offer = { kind: 'save' | 'update'; origin: string; account: string };

function LatchMark() {
  return <svg aria-hidden="true" viewBox="0 0 32 32" width="34" height="34" fill="currentColor">
    <path d="M2 7H20L26 12L21 16H17L12 12H2Z M30 25H12L6 20L11 16H15L20 20H30Z" />
  </svg>;
}

export function App() {
  const [scenario, setScenario] = useState<Scenario>('successful');
  const [offer, setOffer] = useState<Offer | null>(null);
  const [pending, setPending] = useState(false);
  const [status, setStatus] = useState('Ready for a fictional sign-in.');
  const dialog = useRef<HTMLDialogElement>(null);
  const requestButton = useRef<HTMLButtonElement>(null);
  const updating = offer?.kind === 'update';

  useEffect(() => {
    const node = dialog.current;
    if (!node) return;
    if (offer && !node.open) node.showModal();
    if (!offer && node.open) node.close();
  }, [offer]);

  async function preview() {
    if (pending || offer) return;
    if (!isTauri()) {
      setStatus('Open the Latchwell desktop app to run the native preview.');
      return;
    }
    setPending(true);
    try {
      const result = await invoke<Offer | null>('run_fixture', { scenario });
      setOffer(result);
      setStatus(result ? 'A fictional suggestion is ready.' : 'No suggestion for this scenario.');
    } catch {
      setStatus('The local preview could not run. Nothing was saved.');
    } finally {
      setPending(false);
    }
  }

  function dismiss(confirm: boolean) {
    setOffer(null);
    setStatus(confirm ? 'Preview complete. No credential was stored or changed.' : 'Dismissed. Nothing was changed.');
  }

  return <main className="shell">
    <header className="bar"><span className="brand"><LatchMark /><strong>Latchwell</strong></span><span className="label">Desktop preview</span></header>
    <section className="main">
      <p className="label accent">01 / Local fixture</p>
      <h1>Keep secrets close.</h1>
      <p className="lede">See when Latchwell would offer to save a sign-in or update a saved password. This preview uses built-in fictional events only.</p>
      <div className="panel">
        <label htmlFor="scenario">Simulated sign-in</label>
        <select id="scenario" value={scenario} disabled={pending} onChange={(event) => {
          const value = event.currentTarget.value;
          const match = scenarios.find(([key]) => key === value);
          if (match) setScenario(match[0]);
        }}>{scenarios.map(([key, name]) => <option key={key} value={key}>{name}</option>)}</select>
        <button ref={requestButton} className="primary" disabled={pending} onClick={() => void preview()}>Run scenario</button>
        <p className="status" role="status">{status}</p>
      </div>
      <p className="foot">No screen access. No browser attached. No credentials stored.</p>
    </section>
    <dialog ref={dialog} aria-labelledby="save-title" aria-describedby="save-description"
      onCancel={(event) => { event.preventDefault(); dismiss(false); }}
      onClose={() => requestButton.current?.focus()}>
      {offer && <div className="dialog-body">
        <p className="label accent">Fictional sign-in</p>
        <h2 id="save-title">{updating ? 'Update saved password?' : 'Save this sign-in?'}</h2>
        <dl><div><dt>Website</dt><dd className="origin">{offer.origin}</dd></div>
          <div><dt>Account</dt><dd>{offer.account}</dd></div></dl>
        <p id="save-description">{updating ? 'Your saved password stays unchanged unless you approve.' : 'Only you decide what goes into your vault.'} This preview does not store or change anything.</p>
        <div className="actions"><button onClick={() => dismiss(false)}>Not now</button>
          <button className="primary" onClick={() => dismiss(true)}>{updating ? 'Update password' : 'Save sign-in'}</button></div>
      </div>}
    </dialog>
  </main>;
}
