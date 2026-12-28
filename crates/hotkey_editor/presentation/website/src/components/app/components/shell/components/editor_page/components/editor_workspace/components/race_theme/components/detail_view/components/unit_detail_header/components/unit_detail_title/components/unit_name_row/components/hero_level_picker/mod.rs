pub mod components;
mod presentation;
mod style;

use components::hero_level_trigger::HeroLevelTrigger;
use components::level_backdrop::LevelBackdrop;
use components::menu_panel::MenuPanel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{HeroLevelPickerPresentation, use_hero_level_picker};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeroLevelPicker() -> Element {
    let HeroLevelPickerPresentation {
        open_state,
        level_text,
        toggle,
        close_handler,
        dismiss,
    } = use_hero_level_picker();
    rsx! {
        div {
            class: CLASS,
            HeroLevelTrigger {
                text: level_text,
                open_state,
                click_handler: toggle,
            }
            if open_state {
                MenuPanel {
                    close_handler,
                }
                LevelBackdrop {
                    click_handler: dismiss,
                }
            }
        }
    }
}

assert_component!(HeroLevelPicker);
