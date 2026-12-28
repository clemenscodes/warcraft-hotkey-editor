pub mod components;
mod model;
mod view;

pub use view::UnitPositionPagerCardHostView;
mod style;

use components::unit_position_pager_card::UnitPositionPagerCard;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitPositionPagerCardHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitPositionPagerCardHost(props: UnitPositionPagerCardHostView) -> Element {
    let model = UnitPositionPagerCardHostModel::from(&props);
    let unit = model.unit;
    rsx! {
        div {
            class: CLASS,
            UnitPositionPagerCard {
                unit,
            }
        }
    }
}

assert_component!(UnitPositionPagerCardHost);
