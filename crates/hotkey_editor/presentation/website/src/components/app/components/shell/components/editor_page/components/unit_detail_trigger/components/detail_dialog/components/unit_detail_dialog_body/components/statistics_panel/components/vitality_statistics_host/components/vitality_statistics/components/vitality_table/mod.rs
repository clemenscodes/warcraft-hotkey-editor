pub mod components;
mod model;
mod view;

pub use view::VitalityTableView;
mod style;

use components::hit_points_row::HitPointsRow;
use components::mana_row::ManaRow;
use components::regeneration_condition_note::RegenerationConditionNote;
use components::vitality_heading_row::VitalityHeadingRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::VitalityTableModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn VitalityTable(props: VitalityTableView) -> Element {
    let model = VitalityTableModel::from(&props);
    let hit_points = model.hit_points;
    let hit_points_regeneration = model.hit_points_regeneration;
    let mana = model.mana;
    let mana_regeneration = model.mana_regeneration;
    rsx! {
        div {
            class: CLASS,
            VitalityHeadingRow {}
            HitPointsRow {
                value: hit_points,
                regeneration: hit_points_regeneration,
            }
            ManaRow {
                value: mana,
                regeneration: mana_regeneration,
            }
            RegenerationConditionNote {
                regeneration: hit_points_regeneration,
            }
        }
    }
}

assert_component!(VitalityTable);
