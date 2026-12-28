pub mod components;
mod model;
mod view;

pub use view::DefenseStatisticsHostView;
mod style;

use components::defense_statistics::DefenseStatistics;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DefenseStatisticsHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DefenseStatisticsHost(props: DefenseStatisticsHostView) -> Element {
    let model = DefenseStatisticsHostModel::from(&props);
    let armor = model.armor;
    let defense_type = model.defense_type;
    let effective_hit_points = model.effective_hit_points;
    let evasion = model.evasion;
    rsx! {
        div {
            class: CLASS,
            DefenseStatistics {
                armor,
                defense_type,
                effective_hit_points,
                evasion,
            }
        }
    }
}

assert_component!(DefenseStatisticsHost);
