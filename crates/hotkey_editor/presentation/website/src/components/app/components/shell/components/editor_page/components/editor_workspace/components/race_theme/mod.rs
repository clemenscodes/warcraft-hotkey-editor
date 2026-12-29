pub mod components;
mod style;

use crate::services::navigation::context::use_view_navigation;
use components::detail_view::DetailView;
use components::human_race_theme::HumanRaceTheme;
use components::neutral_race_theme::NeutralRaceTheme;
use components::nightelf_race_theme::NightelfRaceTheme;
use components::orc_race_theme::OrcRaceTheme;
use components::undead_race_theme::UndeadRaceTheme;
use components::unit_list::UnitList;
use dioxus::prelude::{Element, ReadableExt, component, dioxus_elements, rsx};
use hotkey_editor_application::race::Race;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RaceTheme() -> Element {
    let race = *use_view_navigation().active_race().read();
    rsx! {
        div {
            class: CLASS,
            match race {
                Race::Human => rsx! {
                    HumanRaceTheme {}
                },
                Race::Orc => rsx! {
                    OrcRaceTheme {}
                },
                Race::Undead => rsx! {
                    UndeadRaceTheme {}
                },
                Race::NightElf => rsx! {
                    NightelfRaceTheme {}
                },
                Race::Neutral => rsx! {
                    NeutralRaceTheme {}
                },
            }
            UnitList {}
            DetailView {}
        }
    }
}

assert_component!(RaceTheme);
