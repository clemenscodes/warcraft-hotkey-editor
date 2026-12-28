pub mod components;
mod model;
mod view;

pub use view::ToastListView;
mod style;

use components::toast_list_item::ToastListItem;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastListModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastList(props: ToastListView) -> Element {
    let model = ToastListModel::from(&props);
    let toasts = model.toasts;
    let remove_handler = model.remove_handler;
    rsx! {
        ol {
            class: CLASS,
            for record in toasts {
                ToastListItem {
                    key: "{record.identifier()}",
                    record,
                    remove_handler,
                }
            }
        }
    }
}

assert_component!(ToastList);
