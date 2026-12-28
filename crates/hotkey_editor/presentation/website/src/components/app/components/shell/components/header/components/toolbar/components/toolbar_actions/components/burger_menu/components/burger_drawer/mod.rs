pub mod components;
mod model;
mod view;

pub use view::BurgerDrawerView;
mod style;

use components::burger_drawer_header::BurgerDrawerHeader;
use components::drawer_body::DrawerBody;
use dioxus::prelude::{Element, EventHandler, MouseEvent, component, dioxus_elements, rsx};
use model::BurgerDrawerModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerDrawer(props: BurgerDrawerView) -> Element {
    let model = BurgerDrawerModel::from(&props);
    let close_handler = model.close_handler;
    let close_click = EventHandler::new(move |_event: MouseEvent| close_handler.call(()));
    rsx! {
        aside {
            class: CLASS,
            id: "burger-drawer",
            role: "navigation",
            aria_label: "Menu",
            BurgerDrawerHeader {
                click_handler: close_click,
            }
            DrawerBody {
                close_handler,
            }
        }
    }
}

assert_component!(BurgerDrawer);
