mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::ResolveItemView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ResolveItemModel;
use presentation::{ResolveItemPresentation, use_resolve_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ResolveItem(props: ResolveItemView) -> Element {
    let model = ResolveItemModel::from(&props);
    let ResolveItemPresentation {
        icon,
        label,
        state,
        role,
        click_handler,
    } = use_resolve_item(&model);
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state: false,
                role,
                popup_kind: None,
                expansion_state: None,
                press_state: None,
                accessible_label: None,
                click_handler,
            }
        }
    }
}

assert_component!(ResolveItem);
