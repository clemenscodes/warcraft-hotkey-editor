pub mod components;
mod model;
mod view;

pub use view::SearchClearView;
mod style;

use components::search_clear_icon::SearchClearIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SearchClearModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SearchClear(props: SearchClearView) -> Element {
    let model = SearchClearModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Clear search",
            onclick: click_handler,
            SearchClearIcon {}
        }
    }
}

assert_component!(SearchClear);
