use super::bound_rows::choice_row;
use crate::i18n::tr;
use crate::state::{AppState, Theme};
use adw::prelude::*;

pub fn appearance_group(state: &AppState) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::builder()
        .title(tr("Appearance"))
        .build();

    let theme_row = choice_row::<Theme>(state, "theme", tr("Theme").as_str());
    theme_row.set_subtitle(&tr(
        "Colors of the launcher. Omarchy follows your desktop theme.",
    ));

    group.add(&theme_row);
    group
}
