pub mod components;
mod presentation;
mod style;

use components::menu_backdrop::MenuBackdrop;
use components::burger_drawer::BurgerDrawer;
use components::first_visit_hint::FirstVisitHint;
use crate::components::app::components::shell::components::header::components::toolbar::components::button_icon::ButtonIcon;
use crate::components::app::components::shell::components::icons::ICON_BURGER;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::{BurgerMenuView, use_burger_menu};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerMenu() -> Element {
    let view = use_burger_menu();
    let BurgerMenuView {
        open_state,
        toggle,
        close_handler,
        close_click_handler,
    } = view;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Open menu",
            aria_expanded: "{open_state}",
            aria_controls: "burger-drawer",
            onclick: toggle,
            ButtonIcon {
                icon: ICON_BURGER,
            }
        }
        FirstVisitHint {}
        if open_state {
            MenuBackdrop {
                click_handler: close_click_handler,
            }
            BurgerDrawer {
                close_handler,
            }
        }
    }
}

assert_component!(BurgerMenu);
