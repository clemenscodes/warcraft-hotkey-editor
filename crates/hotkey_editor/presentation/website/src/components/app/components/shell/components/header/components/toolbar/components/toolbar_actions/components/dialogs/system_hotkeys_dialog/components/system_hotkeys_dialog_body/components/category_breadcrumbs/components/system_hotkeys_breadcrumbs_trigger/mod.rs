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
pub fn SystemHotkeysBreadcrumbsTrigger(props: SystemHotkeysBreadcrumbsTriggerView) -> Element {
    let model = SystemHotkeysBreadcrumbsTriggerModel::from(&props);
    let label_text = model.label.clone();
    let caret_state = model.open_state;
    let open_state = model.open_state;
    let toggle_handler = model.toggle_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_haspopup: "listbox",
            aria_expanded: open_state,
            onclick: toggle_handler,
            CategoryTriggerLabel {
                text: label_text,
            }
            SystemHotkeysBreadcrumbsTriggerCaret {
                open_state: caret_state,
            }
        }
    }
}

assert_component!(SystemHotkeysBreadcrumbsTrigger);
