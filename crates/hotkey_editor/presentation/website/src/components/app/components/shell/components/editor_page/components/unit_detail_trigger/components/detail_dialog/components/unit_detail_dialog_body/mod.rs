pub mod components;
mod model;
mod view;

pub use view::UnitDetailDialogBodyView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::statistics_panel::StatisticsPanel;
use components::unit_detail_dialog_introduction::UnitDetailDialogIntroduction;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailDialogBody(props: UnitDetailDialogBodyView) -> Element {
    let model = UnitDetailDialogBodyModel::from(&props);
    let portrait_address = model.portrait_address;
    let description_text = model.description_text;
    let unit_identity = model.unit_identity;
    let has_hero_attributes = model.has_hero_attributes;
    rsx! {
        div {
            class: CLASS,
            UnitDetailDialogIntroduction {
                portrait_address,
                description_text,
            }
            StatisticsPanel {
                unit_identity,
                has_hero_attributes,
            }
        }
    }
}

assert_component!(UnitDetailDialogBody);
