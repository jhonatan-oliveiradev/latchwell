# Latchwell

A standalone Windows vault in development, built with Rust, Tauri 2 and React. The first desktop preview is for fictional sign-ins only. It is not a credential manager yet and is not intended for real credentials.

## Run the preview

Use Node 22.12+ (CI uses 24), stable Rust and the Windows Tauri prerequisites (MSVC and WebView2).

    npm ci
    npm run desktop

Choose a fictional scenario and select **Run scenario**. A confirmed sign-in on a new account can produce **Save this sign-in?**. A confirmed password change for an existing account can produce **Update saved password?**. The destination and account are visible first, and no button stores or changes any credential. **Not now** dismisses the suggestion. There is no connection to Orla or any other browser.

## Checks

    npm test
    npm run build
    rustc --edition=2021 --test tests/prompt_policy.rs -o prompt-policy-tests.exe
    ./prompt-policy-tests.exe
    cargo test --locked --release --manifest-path crates/vault-core/Cargo.toml -- --test-threads=1
    npm run desktop:check

Run the generated policy test executable after compiling it. GitHub Actions runs these checks on Windows and assembles an unsigned NSIS installer for validation without publishing it.

The [experimental vault core](docs/vault-core.md) is a standalone Rust crate tested with synthetic data. Neither the desktop preview nor browser pages can call it. The preview still cannot store real credentials.

## Languages

English is always available; Portuguese and Spanish are loaded from local packages when selected. Windows can suggest the language on first launch, and the NSIS installer has a separate language selector. See [language behavior](docs/languages.md).

## Privacy boundary and design

[The save suggestion boundary](docs/save-sign-in.md) defines what this preview can and cannot do. It does not take screenshots, run OCR, monitor the keyboard or clipboard, observe other apps, receive real credentials, or store anything. One application IPC command accepts a fixed list of scenario IDs. The second returns only a supported UI language suggestion. Both are limited to the single local window.

Visual tokens follow Latchwell’s dark identity. The public preview uses semantic native HTML controls; private shared UI source is not redistributed here. Reusable UI changes belong in the central design system through its approved distribution path, not in a local product fork.
