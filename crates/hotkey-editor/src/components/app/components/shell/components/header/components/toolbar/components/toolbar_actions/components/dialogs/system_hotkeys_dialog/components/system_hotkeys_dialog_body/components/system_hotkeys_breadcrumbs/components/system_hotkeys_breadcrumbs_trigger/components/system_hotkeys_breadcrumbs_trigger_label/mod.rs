mod model;
mod view;

pub use view::SystemHotkeysBreadcrumbsTriggerLabelView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemHotkeysBreadcrumbsTriggerLabelModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysBreadcrumbsTriggerLabel(
    props: SystemHotkeysBreadcrumbsTriggerLabelModel,
) -> Element {
    let text = props.text;
    rsx! {
        span {
            class: CLASS,
            {text}
        }
    }
}

assert_component!(SystemHotkeysBreadcrumbsTriggerLabel);
