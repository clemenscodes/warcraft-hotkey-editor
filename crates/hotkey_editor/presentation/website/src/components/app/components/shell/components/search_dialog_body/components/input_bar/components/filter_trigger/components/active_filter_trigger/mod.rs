mod model;
mod view;

pub use view::ActiveFilterTriggerView;
mod style;

use super::filter_trigger_icon::FilterTriggerIcon;
use super::selection_badge::SelectionBadge;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveFilterTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveFilterTrigger(props: ActiveFilterTriggerView) -> Element {
    let model = ActiveFilterTriggerModel::from(&props);
    let count = model.count;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Filter",
            aria_expanded: true,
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

assert_component!(ActiveFilterTrigger);
