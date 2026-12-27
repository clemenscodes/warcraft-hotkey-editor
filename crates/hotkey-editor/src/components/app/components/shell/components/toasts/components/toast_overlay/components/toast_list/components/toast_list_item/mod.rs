pub mod components;
mod model;
mod view;

pub use view::ToastListItemView;
mod style;

use components::toast::Toast;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastListItemModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastListItem(props: ToastListItemModel) -> Element {
    let record = props.record;
    let on_remove = props.on_remove;
    rsx! {
        li {
            class: CLASS,
            Toast {
                record,
                on_remove,
            }
        }
    }
}

assert_component!(ToastListItem);
