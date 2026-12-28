pub mod components;
mod model;
mod presentation;
mod view;

pub use view::DefenseStatisticsView;
mod style;

use super::super::super::icon_frame_host::IconFrameHost;
use components::defense_rows::DefenseRows;
use components::matchup_row::MatchupRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DefenseStatisticsModel;
use presentation::DefenseFigures;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DefenseStatistics(props: DefenseStatisticsView) -> Element {
    let model = DefenseStatisticsModel::from(&props);
    let DefenseFigures {
        icon_source,
        icon_alternative,
        armor,
        defense_type,
        effective_hit_points,
        evasion,
    } = DefenseFigures::from(&model);
    rsx! {
        div {
            class: CLASS,
            IconFrameHost {
                source: icon_source,
                alternative: icon_alternative,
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

assert_component!(DefenseStatistics);
