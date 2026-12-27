mod model;
mod view;

pub use view::PrimaryMenuItemView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::components::burger_menu_item_icon::BurgerMenuItemIcon;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::burger_drawer_body::components::burger_menu_item::components::burger_menu_item_label::BurgerMenuItemLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PrimaryMenuItemModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PrimaryMenuItem(props: PrimaryMenuItemModel) -> Element {
    let icon = props.icon;
    let label = props.label;
    let lock_state = props.lock_state;
    let role = props.role;
    let aria_haspopup = props.aria_haspopup;
    let expansion_state = props.expansion_state;
    let press_state = props.press_state;
    let aria_label = props.aria_label;
    let onclick = props.onclick;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            role,
            aria_haspopup,
            aria_expanded: expansion_state,
            aria_pressed: press_state,
            aria_label,
            disabled: lock_state,
            onclick,
            BurgerMenuItemIcon {
                svg: icon,
            }
            BurgerMenuItemLabel {
                text: label,
            }
        }
    }
}

assert_component!(PrimaryMenuItem);
