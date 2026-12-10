// This gate accepts only trusted state classifications, not credential values.
#[derive(Clone, Copy)]
pub struct LoginSignal {
    pub connector_enabled: bool,
    pub trusted_https_origin: bool,
    pub foreground: bool,
    pub user_initiated: bool,
    pub event_confirmed: bool,
    pub vault_unlocked: bool,
}

#[derive(Clone, Copy)]
pub enum Event {
    SignIn,
    PasswordChange,
}

#[derive(Clone, Copy)]
pub enum SavedMatch {
    NewAccount,
    ExistingUnchanged,
    // The trusted client verified the exact origin and the same saved account.
    ExistingChanged,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Suggestion {
    Save,
    Update,
}

pub fn suggest(signal: LoginSignal, event: Event, account: SavedMatch) -> Option<Suggestion> {
    if !signal.connector_enabled
        || !signal.trusted_https_origin
        || !signal.foreground
        || !signal.user_initiated
        || !signal.event_confirmed
        || !signal.vault_unlocked
    {
        return None;
    }

    match (event, account) {
        (Event::SignIn, SavedMatch::NewAccount) => Some(Suggestion::Save),
        (Event::PasswordChange, SavedMatch::ExistingChanged) => Some(Suggestion::Update),
        _ => None,
    }
}
