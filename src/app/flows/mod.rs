pub(crate) mod bookmarked;
pub(crate) mod details_actions;
pub(crate) mod edit_config;
pub(crate) mod latest;
pub(crate) mod mail_list;
mod open_patchset;

use crate::{app::popup::AppPopup, lore::domain::patch::Patch};

/// Copies `patch`'s Message-ID (for `b4 shazam`) or lore link to the
/// clipboard and returns a popup saying what was copied.
pub(crate) fn copy_message_id(patch: &Patch, link: bool) -> AppPopup {
    let href = &patch.message_id().href;
    let text = match link {
        true => href.replacen("http://", "https://", 1),
        false => href
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string(),
    };
    match crate::infrastructure::clipboard::copy(&text) {
        true => AppPopup::info("Copied", text),
        false => AppPopup::info("Copy failed", "Install wl-clipboard or xclip"),
    }
}
