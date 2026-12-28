pub mod components;
mod model;
mod view;

pub use view::DefenseRowsView;
mod style;

use components::armor_row::ArmorRow;
use components::defense_type_row::DefenseTypeRow;
use components::effective_hit_points_row::EffectiveHitPointsRow;
use components::evasion_row::EvasionRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DefenseRowsModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DefenseRows(props: DefenseRowsView) -> Element {
    let model = DefenseRowsModel::from(&props);
    let armor = model.armor;
    let defense_type = model.defense_type;
    let effective_hit_points = model.effective_hit_points;
    let evasion = model.evasion;
    rsx! {
        div {
            class: CLASS,
            ArmorRow {
                value: armor,
            }
            DefenseTypeRow {
                value: defense_type,
            }
            EffectiveHitPointsRow {
                value: effective_hit_points,
            }
            EvasionRow {
                value: evasion,
            }
        }
    }
}

assert_component!(DefenseRows);
