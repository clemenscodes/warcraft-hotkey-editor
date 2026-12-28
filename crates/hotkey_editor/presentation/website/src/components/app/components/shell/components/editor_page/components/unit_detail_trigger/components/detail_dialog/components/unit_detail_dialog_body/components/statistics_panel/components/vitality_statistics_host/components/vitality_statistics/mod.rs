pub mod components;
mod model;
mod view;

pub use view::VitalityStatisticsView;
mod style;

use components::vitality_table::VitalityTable;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::VitalityStatisticsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn VitalityStatistics(props: VitalityStatisticsView) -> Element {
    let model = VitalityStatisticsModel::from(&props);
    let hit_points = model.hit_points;
    let hit_points_regeneration = model.hit_points_regeneration;
    let mana = model.mana;
    let mana_regeneration = model.mana_regeneration;
    rsx! {
        div {
            class: CLASS,
            VitalityTable {
                hit_points,
                hit_points_regeneration,
                mana,
                mana_regeneration,
            }
        }
    }
}

assert_component!(VitalityStatistics);
