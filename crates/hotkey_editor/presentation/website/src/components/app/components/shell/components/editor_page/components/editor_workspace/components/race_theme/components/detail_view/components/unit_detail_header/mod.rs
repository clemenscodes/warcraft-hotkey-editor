pub mod components;
mod model;
mod view;

pub use view::UnitDetailHeaderView;
mod style;

use components::unit_detail_title::UnitDetailTitle;
use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::UnitDetailTrigger;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailHeader(props: UnitDetailHeaderView) -> Element {
    let model = UnitDetailHeaderModel::from(&props);
    let icon_address = model.portrait_address;
    let unit_name = model.unit_name;
    let unit_identity = model.unit_identity;
    let has_hero_attributes = model.has_hero_attributes;
    rsx! {
        header {
            class: CLASS,
            UnitDetailTrigger {
                icon_address,
                unit_identity,
            }
            UnitDetailTitle {
                unit_name,
                unit_identity,
                has_hero_attributes,
            }
        }
    }
}

assert_component!(UnitDetailHeader);
