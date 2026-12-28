mod model;
mod view;

pub use view::IdleFilterTriggerView;
mod style;

use super::filter_trigger_icon::FilterTriggerIcon;
use super::selection_badge::SelectionBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IdleFilterTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IdleFilterTrigger(props: IdleFilterTriggerView) -> Element {
    let model = IdleFilterTriggerModel::from(&props);
    let count = model.count;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Filter",
            aria_expanded: false,
            onclick: click_handler,
            FilterTriggerIcon {}
            if count > 0 {
                SelectionBadge {
                    count,
                }
            }
        }
    }
}

assert_component!(IdleFilterTrigger);
