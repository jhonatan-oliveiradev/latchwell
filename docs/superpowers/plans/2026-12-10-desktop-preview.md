# Windows preview: no-observation save suggestion

## Scope

Build a standalone Windows Tauri shell, a React preview, and a pure Rust eligibility policy. A local window can invoke one fixed synthetic scenario. No vault, browser listener, global hotkey, accessibility access, screen/capture API, remote navigation capability, clipboard, telemetry or storage.

## Evidence

1. In tests/privacy.test.mjs, check the single permission, local-only window and fixed fixture invocation.
2. In tests/prompt_policy.rs, require all eligibility gates. A void or rejected signal must not suggest anything.
3. Use the single built-in positive scenario to render the proposed English prompt. The two actions close it without storing anything.
4. Run the two contract checks, the Rust policy tests, the frontend build and the Windows native compile. No release.

## Follow-up gate

Define and review the standalone encrypted vault and local approval before adding any optional connector. Perform an installed Windows UI smoke and review the actual binary before any real credentials enter the product.
