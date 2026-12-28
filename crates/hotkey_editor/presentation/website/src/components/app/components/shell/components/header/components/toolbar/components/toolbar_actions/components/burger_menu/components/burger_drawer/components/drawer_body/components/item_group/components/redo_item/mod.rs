mod data;
mod model;
mod presentation;
mod style;
mod view;

pub use view::RedoItemView;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::BurgerMenuItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::RedoItemModel;
use presentation::{RedoItemPresentation, use_redo_item};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn RedoItem(props: RedoItemView) -> Element {
    let model = RedoItemModel::from(&props);
    let RedoItemPresentation {
        icon,
        label,
        state,
        lock_state,
        role,
        click_handler,
    } = use_redo_item(&model);
    rsx! {
        div {
            class: CLASS,
            BurgerMenuItem {
                icon,
                label,
                state,
                lock_state,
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

assert_component!(RedoItem);
