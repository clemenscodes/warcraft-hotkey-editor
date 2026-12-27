pub mod components;
mod model;
mod view;

pub use view::SystemHotkeysBreadcrumbsTriggerView;
mod style;

use components::category_trigger_label::CategoryTriggerLabel;
use components::system_hotkeys_breadcrumbs_trigger_caret::SystemHotkeysBreadcrumbsTriggerCaret;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SystemHotkeysBreadcrumbsTriggerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysBreadcrumbsTrigger(props: SystemHotkeysBreadcrumbsTriggerModel) -> Element {
    let label_text = props.label.clone();
    let caret_is_open = props.is_open;
    let is_open = props.is_open;
    let on_toggle = props.on_toggle;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_haspopup: "listbox",
            aria_expanded: is_open,
            onclick: on_toggle,
            CategoryTriggerLabel {
                text: label_text,
            }
            SystemHotkeysBreadcrumbsTriggerCaret {
                is_open: caret_is_open,
            }
        }
    }
}

assert_component!(SystemHotkeysBreadcrumbsTrigger);
