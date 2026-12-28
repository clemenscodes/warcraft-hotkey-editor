mod model;
mod view;

pub use view::InactiveCategoryTabView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InactiveCategoryTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InactiveCategoryTab(props: InactiveCategoryTabView) -> Element {
    let model = InactiveCategoryTabModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            role: "option",
            aria_selected: false,
            aria_current: "false",
            onclick: click_handler,
            {label}
        }
    }
}

assert_component!(InactiveCategoryTab);
