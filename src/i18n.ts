export const languageNames = {
  en: 'English',
  'pt-BR': 'Português (Brasil)',
  es: 'Español',
} as const;

export type Language = keyof typeof languageNames;
export const english = {
  appMode: 'Desktop preview',
  section: '01 / Local fixture',
  headline: 'Keep secrets close.',
  intro: 'See when Latchwell would offer to save a sign-in or update a saved password. This preview uses built-in fictional events only.',
  scenarioLabel: 'Simulated sign-in',
  successful: 'Successful sign-in',
  failed: 'Failed sign-in',
  alreadySaved: 'Already saved',
  connectorOff: 'Integration off',
  background: 'Background tab',
  vaultLocked: 'Vault locked',
  passwordChanged: 'Confirmed password change',
  unconfirmedChange: 'Unconfirmed password change',
  run: 'Run scenario',
  idle: 'Ready for a fictional sign-in.',
  desktopOnly: 'Open the Latchwell desktop app to run the native preview.',
  offerReady: 'A fictional suggestion is ready.',
  noOffer: 'No suggestion for this scenario.',
  runError: 'The local preview could not run. Nothing was saved.',
  completed: 'Preview complete. No credential was stored or changed.',
  dismissed: 'Dismissed. Nothing was changed.',
  privacy: 'No screen access. No browser attached. No credentials stored.',
  fictional: 'Fictional sign-in',
  saveTitle: 'Save this sign-in?',
  updateTitle: 'Update saved password?',
  website: 'Website',
  account: 'Account',
  saveNote: 'Only you decide what goes into your vault.',
  updateNote: 'Your saved password stays unchanged unless you approve.',
  previewNote: 'This preview does not store or change anything.',
  cancel: 'Not now',
  save: 'Save sign-in',
  update: 'Update password',
  settings: 'Language settings',
  languageLabel: 'App language',
  windowsSuggestion: 'Suggested from your Windows display language:',
  useSuggested: 'Use suggested language',
  keepEnglish: 'Keep English',
  loadError: 'Could not load that language. Your current language is unchanged.',
};

export type Messages = typeof english;
const preferenceKey = 'latchwell.language.v1';
type StorageAccess = Pick<Storage, 'getItem' | 'setItem'>;

export function languageChoice(value: unknown): Language | null {
  return value === 'en' || value === 'pt-BR' || value === 'es' ? value : null;
}

export function readLanguage(storage?: StorageAccess): Language | null {
  try {
    return languageChoice((storage ?? window.localStorage).getItem(preferenceKey));
  } catch {
    return null;
  }
}

export function storeLanguage(language: Language, storage?: StorageAccess): void {
  if (!languageChoice(language)) return;
  try {
    (storage ?? window.localStorage).setItem(preferenceKey, language);
  } catch {
    // Desktop policy can deny storage. The choice still applies for this session.
  }
}

export async function loadMessages(language: Language): Promise<Messages> {
  // Compiled, app-local assets only. UI strings are plain text, never executable packs.
  switch (language) {
    case 'en': return english;
    case 'pt-BR': return (await import('./locales/pt-BR.ts')).messages;
    case 'es': return (await import('./locales/es.ts')).messages;
  }
}
