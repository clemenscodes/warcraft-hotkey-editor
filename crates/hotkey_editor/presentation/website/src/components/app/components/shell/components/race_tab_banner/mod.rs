pub mod components;
mod model;
mod view;

pub use view::RaceTabBannerView;

use components::human_race_tab::HumanRaceTab;
use components::neutral_race_tab::NeutralRaceTab;
use components::nightelf_race_tab::NightelfRaceTab;
use components::orc_race_tab::OrcRaceTab;
use components::undead_race_tab::UndeadRaceTab;
use dioxus::prelude::{Element, component, rsx};
use hotkey_editor_application::race::Race;
use model::RaceTabBannerModel;
use tw_macro::assert_component;

#[component]
pub fn RaceTabBanner(props: RaceTabBannerView) -> Element {
    let model = RaceTabBannerModel::from(&props);
    let RaceTabBannerModel {
        race,
        activity,
        label,
        click_handler,
        key_press_handler,
    } = model;
    match race {
        Race::Human => rsx! {
            HumanRaceTab {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        },
        Race::Orc => rsx! {
            OrcRaceTab {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        },
        Race::NightElf => rsx! {
            NightelfRaceTab {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        },
        Race::Undead => rsx! {
            UndeadRaceTab {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        },
        Race::Neutral => rsx! {
            NeutralRaceTab {
                activity,
                label,
                click_handler,
                key_press_handler,
            }
        },
    }
}

assert_component!(RaceTabBanner);
