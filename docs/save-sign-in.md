# Save sign-in: privacy boundary

## Preview behavior

The app owns all scenarios and generates only fictional metadata. It accepts one enum, not a username, a password, a page, a file, or an arbitrary system event. The Rust eligibility rule offers to save only when the simulated connector is opted in, the site is trusted, the event was initiated in the foreground and confirmed, and the simulated vault is unlocked. A confirmed sign-in may offer to save a new account. A confirmed password-change flow may offer to update the same existing account for the exact HTTPS origin. An unchanged password, mistyped sign-in, or ambiguous match does not suggest an update. No suggestion is itself consent. Neither preview action stores or sends any data.

**Save this sign-in?**  
**Website**: exact HTTPS origin  
**Account**: selected account  
**Only you decide what goes into your vault.**  
**Not now** · **Save sign-in**

**Update saved password?**  
**Your saved password stays unchanged unless you approve.**  
**Not now** · **Update password**

## Product guardrails for a future opt-in connector

- Standalone vault by default. No screenshots, screen sharing, OCR, global keyboard hooks, clipboard monitoring, accessibility inspection of other apps, arbitrary DOM collection, or desktop observation. Browser integration is off until paired by the user and can be disconnected.
- Request a suggestion only for a user-initiated sign-in through an enabled connector. Do not treat form submission as success. If success or the destination cannot be established, do not offer automatic capture; retain a manual entry flow.
- The proposal carries the minimum metadata to review. The password itself is not part of the suggestion message. A future credential transfer requires an independently reviewed local handoff, explicit save approval, verification of the original site and request, and an unlocked vault. Cancel on mismatch, disconnect, or timeout. No background upload or synchronization. Never overwrite a previous credential until the approved replacement is successfully committed; cancellation or failure leaves the old entry untouched.
- No actual credentials in telemetry, logs, crash reports, or UI automation. API keys are a separate, explicit entry flow; the login connector has no access to them.
- No account or runtime dependency on Orla. The first supported connector may be Orla, but it is separate and optional.

Installed build verification, encryption and recovery, local confirmation and connector review are separate release requirements. Local-only design reduces exposure; it is not a guarantee against an already compromised device.
