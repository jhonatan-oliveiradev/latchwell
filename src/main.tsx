import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App';

const mount = document.getElementById('root');
if (!mount) throw new Error('Missing Latchwell root.');
createRoot(mount).render(<StrictMode><App /></StrictMode>);
