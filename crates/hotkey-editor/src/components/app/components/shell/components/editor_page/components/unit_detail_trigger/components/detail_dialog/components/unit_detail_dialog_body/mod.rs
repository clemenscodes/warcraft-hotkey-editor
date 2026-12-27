pub mod components;
mod model;
mod view;

pub use view::UnitDetailDialogBodyView;
mod style;

use crate::components::app::components::shell::components::editor_page::components::unit_detail_trigger::components::detail_dialog::components::unit_detail_dialog_body::components::stats_panel::StatsPanel;
use components::unit_detail_dialog_intro::UnitDetailDialogIntro;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::UnitDetailDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn UnitDetailDialogBody(props: UnitDetailDialogBodyModel) -> Element {
    let portrait_url = props.portrait_url;
    let description_text = props.description_text;
    let combat = props.combat;
    let hero_attributes = props.hero_attributes;
    let evasion = props.evasion;
    rsx! {
        div {
            class: CLASS,
            UnitDetailDialogIntro {
                portrait_url,
                description_text,
            }
            StatsPanel {
                combat,
                hero_attributes,
                evasion,
            }
        }
    }
}

assert_component!(UnitDetailDialogBody);
