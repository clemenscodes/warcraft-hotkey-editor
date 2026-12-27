pub mod components;
mod model;
mod view;

pub use view::DrawerBodyView;
mod style;

use components::item_group::ItemGroup;
use components::layout_item::LayoutItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DrawerBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DrawerBody(props: DrawerBodyModel) -> Element {
    let on_close = props.on_close;
    rsx! {
        div {
            class: CLASS,
            LayoutItem {}
            ItemGroup {
                on_close,
            }
        }
    }
}

assert_component!(DrawerBody);
