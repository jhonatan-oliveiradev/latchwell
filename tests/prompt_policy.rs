#[path = "../src-tauri/src/prompt_policy.rs"]
mod prompt_policy;

use prompt_policy::{suggest, Event, LoginSignal, SavedMatch, Suggestion};

const ELIGIBLE: LoginSignal = LoginSignal {
    connector_enabled: true,
    trusted_https_origin: true,
    foreground: true,
    user_initiated: true,
    event_confirmed: true,
    vault_unlocked: true,
};

#[test]
fn offers_save_only_for_a_new_completed_opted_in_sign_in() {
    assert_eq!(
        suggest(ELIGIBLE, Event::SignIn, SavedMatch::NewAccount),
        Some(Suggestion::Save)
    );
    assert_eq!(
        suggest(ELIGIBLE, Event::SignIn, SavedMatch::ExistingUnchanged),
        None
    );
}

#[test]
fn each_eligibility_condition_fails_closed_for_both_actions() {
    let denied = [
        LoginSignal {
            connector_enabled: false,
            ..ELIGIBLE
        },
        LoginSignal {
            trusted_https_origin: false,
            ..ELIGIBLE
        },
        LoginSignal {
            foreground: false,
            ..ELIGIBLE
        },
        LoginSignal {
            user_initiated: false,
            ..ELIGIBLE
        },
        LoginSignal {
            event_confirmed: false,
            ..ELIGIBLE
        },
        LoginSignal {
            vault_unlocked: false,
            ..ELIGIBLE
        },
    ];
    for signal in denied {
        assert_eq!(suggest(signal, Event::SignIn, SavedMatch::NewAccount), None);
        assert_eq!(
            suggest(signal, Event::PasswordChange, SavedMatch::ExistingChanged),
            None
        );
    }
}

#[test]
fn verified_change_for_the_same_saved_account_offers_update() {
    assert_eq!(
        suggest(ELIGIBLE, Event::PasswordChange, SavedMatch::ExistingChanged),
        Some(Suggestion::Update)
    );
    assert_eq!(
        suggest(ELIGIBLE, Event::PasswordChange, SavedMatch::NewAccount),
        None
    );
    assert_eq!(
        suggest(
            ELIGIBLE,
            Event::PasswordChange,
            SavedMatch::ExistingUnchanged
        ),
        None
    );
    assert_eq!(
        suggest(ELIGIBLE, Event::SignIn, SavedMatch::ExistingChanged),
        None
    );
}
