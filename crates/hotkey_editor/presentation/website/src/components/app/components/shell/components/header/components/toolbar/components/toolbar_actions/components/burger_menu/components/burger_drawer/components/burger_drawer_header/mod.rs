pub mod components;
mod data;
mod model;
mod view;

pub use view::BurgerDrawerHeaderView;
mod style;

use components::burger_drawer_title::BurgerDrawerTitle;
use components::drawer_close::DrawerClose;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BurgerDrawerHeaderModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerDrawerHeader(props: BurgerDrawerHeaderView) -> Element {
    let model = BurgerDrawerHeaderModel::from(&props);
    let click_handler = model.click_handler;
    rsx! {
        div {
            class: CLASS,
            BurgerDrawerTitle {
                title: data::TITLE,
            }
            DrawerClose {
                click_handler,
            }
        }
    }
}

assert_component!(BurgerDrawerHeader);
