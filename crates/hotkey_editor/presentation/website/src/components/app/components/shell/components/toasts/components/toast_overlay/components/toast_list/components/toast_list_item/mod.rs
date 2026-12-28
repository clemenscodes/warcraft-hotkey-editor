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
pub fn ToastListItem(props: ToastListItemView) -> Element {
    let model = ToastListItemModel::from(&props);
    let record = model.record;
    let remove_handler = model.remove_handler;
    rsx! {
        li {
            class: CLASS,
            Toast {
                record,
                remove_handler,
            }
        }
    }
}

assert_component!(ToastListItem);
