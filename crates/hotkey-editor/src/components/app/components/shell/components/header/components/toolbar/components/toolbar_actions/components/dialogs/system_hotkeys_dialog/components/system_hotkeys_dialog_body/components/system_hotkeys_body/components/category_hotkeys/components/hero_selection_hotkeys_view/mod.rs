pub mod components;
mod presentation;
mod style;

use components::hero_selection_row::HeroSelectionRow;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::dialogs::system_hotkeys_dialog::components::system_hotkeys_dialog_body::components::system_hotkeys_body::components::category_hotkeys::components::system_hotkeys_section_intro::SystemHotkeysSectionIntro;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{use_hero_selection_hotkeys_view, HeroSelectionHotkeysViewModel};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeroSelectionHotkeysView() -> Element {
    let HeroSelectionHotkeysViewModel { caption } = use_hero_selection_hotkeys_view();
    rsx! {
        div {
            class: CLASS,
            SystemHotkeysSectionIntro {
                text: caption,
            }
            HeroSelectionRow {}
        }
    }
}

assert_component!(HeroSelectionHotkeysView);
