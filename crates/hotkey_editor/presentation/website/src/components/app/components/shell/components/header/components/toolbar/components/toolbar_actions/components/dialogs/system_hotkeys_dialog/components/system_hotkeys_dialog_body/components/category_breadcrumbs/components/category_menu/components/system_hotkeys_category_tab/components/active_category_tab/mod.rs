mod model;
mod view;

pub use view::ActiveCategoryTabView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ActiveCategoryTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ActiveCategoryTab(props: ActiveCategoryTabView) -> Element {
    let model = ActiveCategoryTabModel::from(&props);
    let label = model.label;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            role: "option",
            aria_selected: true,
            aria_current: "page",
            onclick: click_handler,
            {label}
        }
    }
}

assert_component!(ActiveCategoryTab);
