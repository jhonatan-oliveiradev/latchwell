#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod prompt_policy;
mod startup_language;

use prompt_policy::{suggest, Event, LoginSignal, SavedMatch, Suggestion};

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum Fixture {
    Successful,
    Failed,
    AlreadySaved,
    ConnectorOff,
    Background,
    VaultLocked,
    PasswordChanged,
    UnconfirmedChange,
}

impl Fixture {
    fn suggestion(self) -> Option<Suggestion> {
        // Only fabricated events exist. No browser bridge or observation capabilities.
        let signal = LoginSignal {
            connector_enabled: !matches!(self, Self::ConnectorOff),
            trusted_https_origin: true,
            foreground: !matches!(self, Self::Background),
            user_initiated: true,
            event_confirmed: !matches!(self, Self::Failed | Self::UnconfirmedChange),
            vault_unlocked: !matches!(self, Self::VaultLocked),
        };

        let (event, account) = match self {
            Self::PasswordChanged | Self::UnconfirmedChange => {
                (Event::PasswordChange, SavedMatch::ExistingChanged)
            }
            Self::AlreadySaved => (Event::SignIn, SavedMatch::ExistingUnchanged),
            _ => (Event::SignIn, SavedMatch::NewAccount),
        };

        suggest(signal, event, account)
    }
}

#[derive(serde::Serialize)]
struct Offer {
    kind: &'static str,
    origin: &'static str,
    account: &'static str,
}

#[tauri::command]
fn run_fixture(
    window: tauri::WebviewWindow,
    scenario: Fixture,
) -> Result<Option<Offer>, &'static str> {
    if window.label() != "main" {
        return Err("Preview not available in this window.");
    }
    Ok(scenario.suggestion().map(|suggestion| Offer {
        kind: match suggestion {
            Suggestion::Save => "save",
            Suggestion::Update => "update",
        },
        origin: "https://studio.example",
        account: "sam@studio.example",
    }))
}

#[tauri::command]
fn startup_locale(window: tauri::WebviewWindow) -> Result<Option<&'static str>, &'static str> {
    if window.label() != "main" {
        return Err("Locale suggestion not available in this window.");
    }
    Ok(startup_language::suggested_language())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![run_fixture, startup_locale])
        .run(tauri::generate_context!())
        .expect("Could not start Latchwell.");
}
