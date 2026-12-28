pub mod components;
mod model;
mod view;

pub use view::CombatStatisticsHostView;
mod style;

use components::combat_statistics::CombatStatistics;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CombatStatisticsHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CombatStatisticsHost(props: CombatStatisticsHostView) -> Element {
    let model = CombatStatisticsHostModel::from(&props);
    let attack = model.attack;
    rsx! {
        div {
            class: CLASS,
            CombatStatistics {
                attack,
            }
        }
    }
}

assert_component!(CombatStatisticsHost);
