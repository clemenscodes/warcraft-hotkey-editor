pub mod components;
mod presentation;
mod style;

use components::menu_backdrop::MenuBackdrop;
use components::burger_drawer::BurgerDrawer;
use components::onboarding_hint::OnboardingHint;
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
        is_open,
        toggle,
        on_close,
        on_close_click,
    } = view;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            aria_label: "Open menu",
            aria_expanded: "{is_open}",
            aria_controls: "burger-drawer",
            onclick: toggle,
            ButtonIcon {
                icon: ICON_BURGER,
            }
        }
        OnboardingHint {}
        if is_open {
            MenuBackdrop {
                onclick: on_close_click,
            }
            BurgerDrawer {
                on_close,
            }
        }
    }
}

assert_component!(BurgerMenu);
