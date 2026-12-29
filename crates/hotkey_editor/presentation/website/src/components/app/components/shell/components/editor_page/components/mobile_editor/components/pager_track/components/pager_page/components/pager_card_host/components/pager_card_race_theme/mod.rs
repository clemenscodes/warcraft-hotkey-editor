pub mod components;
mod model;
mod presentation;
mod view;

pub use view::PagerCardRaceThemeView;

use components::human_pager_card_theme::HumanPagerCardTheme;
use components::neutral_pager_card_theme::NeutralPagerCardTheme;
use components::nightelf_pager_card_theme::NightelfPagerCardTheme;
use components::orc_pager_card_theme::OrcPagerCardTheme;
use components::undead_pager_card_theme::UndeadPagerCardTheme;
use dioxus::prelude::{Element, component, rsx};
use hotkey_editor_application::race::Race;
use model::PagerCardRaceThemeModel;
use presentation::use_pager_card_race_theme;

#[component]
pub fn PagerCardRaceTheme(props: PagerCardRaceThemeView) -> Element {
    let model = PagerCardRaceThemeModel::from(&props);
    let unit_identity = model.unit_identity;
    let race = use_pager_card_race_theme(&model);
    match race {
        Race::Human => rsx! {
            HumanPagerCardTheme {
                unit_identity,
            }
        },
        Race::Orc => rsx! {
            OrcPagerCardTheme {
                unit_identity,
            }
        },
        Race::Undead => rsx! {
            UndeadPagerCardTheme {
                unit_identity,
            }
        },
        Race::NightElf => rsx! {
            NightelfPagerCardTheme {
                unit_identity,
            }
        },
        Race::Neutral => rsx! {
            NeutralPagerCardTheme {
                unit_identity,
            }
        },
    }
}
