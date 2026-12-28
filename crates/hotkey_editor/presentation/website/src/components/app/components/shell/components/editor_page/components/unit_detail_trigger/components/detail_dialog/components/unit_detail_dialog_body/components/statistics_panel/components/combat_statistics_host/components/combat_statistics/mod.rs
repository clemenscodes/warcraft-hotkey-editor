pub mod components;
mod model;
mod presentation;
mod view;

pub use view::CombatStatisticsView;
mod style;

use super::super::super::icon_frame_host::IconFrameHost;
use components::combat_rows::CombatRows;
use components::damage_matchup_row::DamageMatchupRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CombatStatisticsModel;
use presentation::CombatFigures;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CombatStatistics(props: CombatStatisticsView) -> Element {
    let model = CombatStatisticsModel::from(&props);
    let Some(attack) = model.attack else {
        return rsx! {};
    };
    let CombatFigures {
        icon_source,
        icon_alternative,
        damage,
        range,
        speed,
        damage_rate,
        attack_type,
    } = CombatFigures::from(&attack);
    rsx! {
        div {
            class: CLASS,
            IconFrameHost {
                source: icon_source,
                alternative: icon_alternative,
            }
            CombatRows {
                damage,
                range,
                speed,
                damage_rate,
                attack_type,
            }
            DamageMatchupRow {
                attack_type,
            }
        }
    }
}

assert_component!(CombatStatistics);
