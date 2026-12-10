# Language behavior

- The app supports English (en), Brazilian Portuguese (pt-BR) and Spanish (es). The UI displays `Português` for pt-BR; reserve `Português de Portugal` for a future pt-PT translation. English is bundled into the base JavaScript and is the fallback.
- The installed desktop app may call Win32 GetUserDefaultUILanguage to suggest a supported language on first launch. It sends only the mapped supported language or no suggestion to the app's local window. No region, username, or language information is transmitted over the network. A stored explicit choice takes precedence.
- Language settings remain available any time. The app loads Portuguese or Spanish from app-local Vite chunks on first use. Only the explicit UI language preference is stored; no credential data is stored.
- The NSIS installer is configured for English, Portuguese (Brazil), and Spanish. Tauri defaults to the Windows language when supported, otherwise English, and displays the language selector. The selector displays `Português` and retains the Brazilian Portuguese locale (1046). Installer selection and the app preference are separate. The installer's labels do not decide which app assets to install.
- These language assets are very small. Install only the app's own bundled, reviewed assets for this first release and do not download executable translations. A later optional download mechanism would need typed data-only dictionaries verified against a signed manifest, approved version compatibility and a local fallback before activation. Do not add a remote parser or service just for the initial packages.

## Validation

The Windows check builds an unsigned NSIS preview in CI without publishing it. Test interactive selection and the first-launch experience on clean Windows with English, Brazilian Portuguese, Spanish and unsupported display languages before distribution. Browser tests can mock the native locale; that does not prove interactive installer behavior.
