pub mod components;
mod model;
mod view;

pub use view::FilterTriggerView;

use components::active_filter_trigger::ActiveFilterTrigger;
use components::idle_filter_trigger::IdleFilterTrigger;
use dioxus::prelude::{Element, component, rsx};
use model::FilterTriggerModel;
use tw_macro::assert_component;

#[component]
pub fn FilterTrigger(props: FilterTriggerView) -> Element {
    let model = FilterTriggerModel::from(&props);
    let count = model.count;
    let click_handler = model.click_handler;
    match model.activity {
        true => rsx! {
            ActiveFilterTrigger {
                count,
                click_handler,
            }
        },
        false => rsx! {
            IdleFilterTrigger {
                count,
                click_handler,
            }
        },
    }
}

assert_component!(FilterTrigger);
