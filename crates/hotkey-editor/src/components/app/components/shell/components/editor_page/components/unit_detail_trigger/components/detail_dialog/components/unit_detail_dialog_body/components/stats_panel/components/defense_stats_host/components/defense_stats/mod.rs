pub mod components;
mod model;
mod presentation;
mod view;

pub use view::DefenseStatsView;
mod style;

use super::super::super::icon_frame_host::IconFrameHost;
use components::defense_rows::DefenseRows;
use components::matchup_row::MatchupRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DefenseStatsModel;
use presentation::DefenseFigures;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DefenseStats(props: DefenseStatsModel) -> Element {
    let DefenseFigures {
        icon_src,
        icon_alt,
        armor,
        defense_type,
        effective_hit_points,
        evasion,
    } = DefenseFigures::from(&props);
    rsx! {
        div {
            class: CLASS,
            IconFrameHost {
                src: icon_src,
                alt: icon_alt,
            }
            DefenseRows {
                armor,
                defense_type,
                effective_hit_points,
                evasion,
            }
            MatchupRow {
                defense_type,
            }
        }
    }
}

assert_component!(DefenseStats);
