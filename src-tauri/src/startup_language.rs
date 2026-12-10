pub fn language_for_win_id(id: u16) -> Option<&'static str> {
    // PRIMARYLANGID from winnls.h: lower 10 bits.
    match id & 0x03ff {
        0x09 => Some("en"),
        0x16 => Some("pt-BR"),
        0x0a => Some("es"),
        _ => None,
    }
}

#[cfg(windows)]
pub fn suggested_language() -> Option<&'static str> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    // SAFETY: documented Win32 call has no pointers or additional preconditions.
    language_for_win_id(unsafe { GetUserDefaultUILanguage() })
}

#[cfg(not(windows))]
pub fn suggested_language() -> Option<&'static str> {
    None
}
