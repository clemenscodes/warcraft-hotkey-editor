mod model;
mod view;

pub use view::UnitPositionsContentView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::unit_position_detail::UnitPositionDetail;
use crate::components::app::components::shell::components::collisions_page::components::body::components::sidebars::unit_cards_sidebar::UnitCardsSidebar;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitPositionsContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitPositionsContent(props: UnitPositionsContentView) -> Element {
    let model = UnitPositionsContentModel::from(&props);
    let sidebar_units = model.units.clone();
    let detail_units = model.units;
    rsx! {
        div {
            class: CLASS,
            UnitCardsSidebar {
                units: sidebar_units,
            }
            UnitPositionDetail {
                units: detail_units,
            }
        }
    }
}

assert_component!(UnitPositionsContent);
