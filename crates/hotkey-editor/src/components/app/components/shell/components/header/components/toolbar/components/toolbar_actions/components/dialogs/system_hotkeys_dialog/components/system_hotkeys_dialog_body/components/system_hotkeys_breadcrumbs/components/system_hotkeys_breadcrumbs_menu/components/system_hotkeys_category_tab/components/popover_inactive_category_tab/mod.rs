mod model;
mod view;

pub use view::PopoverInactiveCategoryTabView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PopoverInactiveCategoryTabModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PopoverInactiveCategoryTab(props: PopoverInactiveCategoryTabModel) -> Element {
    let label = props.label;
    let on_click = props.on_click;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            role: "option",
            aria_selected: false,
            aria_current: "false",
            onclick: on_click,
            {label}
        }
    }
}

assert_component!(PopoverInactiveCategoryTab);
