mod model;
mod view;

pub use view::PrimaryMenuItemView;
mod style;

use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::components::burger_menu_item_icon::BurgerMenuItemIcon;
use crate::components::app::components::shell::components::header::components::toolbar::components::toolbar_actions::components::burger_menu::components::burger_drawer::components::drawer_body::components::burger_menu_item::components::item_label::ItemLabel;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::PrimaryMenuItemModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn PrimaryMenuItem(props: PrimaryMenuItemView) -> Element {
    let model = PrimaryMenuItemModel::from(&props);
    let icon = model.icon;
    let label = model.label;
    let lock_state = model.lock_state;
    let role = model.role;
    let popup_kind = model.popup_kind;
    let expansion_state = model.expansion_state;
    let press_state = model.press_state;
    let accessible_label = model.accessible_label;
    let click_handler = model.click_handler;
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            role,
            aria_haspopup: popup_kind,
            aria_expanded: expansion_state,
            aria_pressed: press_state,
            aria_label: accessible_label,
            disabled: lock_state,
            onclick: click_handler,
            BurgerMenuItemIcon {
                graphic: icon,
            }
            ItemLabel {
                text: label,
            }
        }
    }
}

assert_component!(PrimaryMenuItem);
