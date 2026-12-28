mod model;
mod view;

pub use view::BurgerMenuItemIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::BurgerMenuItemIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn BurgerMenuItemIcon(props: BurgerMenuItemIconView) -> Element {
    let model = BurgerMenuItemIconModel::from(&props);
    let graphic = model.graphic;
    rsx! {
        span {
            class: CLASS,
            aria_hidden: "true",
            dangerous_inner_html: graphic,
        }
    }
}

assert_component!(BurgerMenuItemIcon);
