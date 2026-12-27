mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::BurgerResolveItemView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::BurgerMenuItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BurgerResolveItemModel;
use presentation::{BurgerResolveItemPresentation, use_burger_resolve_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerResolveItem(props: BurgerResolveItemModel) -> Element {
    let BurgerResolveItemPresentation {
        icon,
        label,
        state,
        lock_state,
        role,
        onclick,
    } = use_burger_resolve_item(&props);
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state,
                role,
                aria_haspopup: None,
                expansion_state: None,
                press_state: None,
                aria_label: None,
                onclick,
            }
        }
    }
}

assert_component!(BurgerResolveItem);
