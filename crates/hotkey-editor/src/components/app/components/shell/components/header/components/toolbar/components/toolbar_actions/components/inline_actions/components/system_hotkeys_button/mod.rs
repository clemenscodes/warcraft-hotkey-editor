mod data;
mod presentation;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::inline_actions::components::toolbar_button::ToolbarButton;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::SystemHotkeysDialog;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{SystemHotkeysButtonPresentation, use_system_hotkeys_button};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SystemHotkeysButton() -> Element {
    let SystemHotkeysButtonPresentation {
        icon,
        aria_label,
        aria_haspopup,
        expansion_state,
        open,
        onpointerdown,
        onclick,
        on_open_change,
    } = use_system_hotkeys_button();
    rsx! {
        div {
            class: CLASS,
            onpointerdown,
            ToolbarButton {
                icon,
                aria_label,
                aria_haspopup,
                expansion_state,
                onclick,
            }
            SystemHotkeysDialog {
                open,
                on_open_change,
            }
        }
    }
}

assert_component!(SystemHotkeysButton);
