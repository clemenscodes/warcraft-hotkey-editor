pub mod components;
mod model;
mod view;

pub use view::UnitDetailTitleView;
mod style;

use components::object_code_label::ObjectCodeLabel;
use components::unit_name_row::UnitNameRow;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailTitle(props: UnitDetailTitleView) -> Element {
    let model = UnitDetailTitleModel::from(&props);
    let unit_name = model.unit_name;
    let unit_identity = model.unit_identity;
    let has_hero_attributes = model.has_hero_attributes;
    rsx! {
        div {
            class: CLASS,
            UnitNameRow {
                unit_name,
                has_hero_attributes,
            }
            ObjectCodeLabel {
                unit_identity,
            }
        }
    }
}

assert_component!(UnitDetailTitle);
