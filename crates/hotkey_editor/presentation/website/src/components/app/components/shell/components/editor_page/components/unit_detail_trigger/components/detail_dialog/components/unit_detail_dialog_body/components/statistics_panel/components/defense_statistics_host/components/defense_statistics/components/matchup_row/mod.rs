pub mod components;
mod data;
mod model;
mod view;

pub use view::MatchupRowView;
mod style;

use components::defense_matchup::DefenseMatchup;
use data::ALL_ATTACK_TYPES;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::MatchupRowModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn MatchupRow(props: MatchupRowView) -> Element {
    let model = MatchupRowModel::from(&props);
    let defense_type = model.defense_type;
    rsx! {
        div {
            class: CLASS,
            for attack_type in ALL_ATTACK_TYPES {
                DefenseMatchup {
                    attack_type,
                    defense_type,
                }
            }
        }
    }
}

assert_component!(MatchupRow);
