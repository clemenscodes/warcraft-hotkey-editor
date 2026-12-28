pub mod components;
mod model;
mod view;

pub use view::ToastContentView;
mod style;

use components::notice_text::NoticeText;
use components::toast_title::ToastTitle;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastContent(props: ToastContentView) -> Element {
    let model = ToastContentModel::from(&props);
    let title = model.title;
    let description = model.description;
    rsx! {
        div {
            class: CLASS,
            ToastTitle {
                title,
            }
            NoticeText {
                description,
            }
        }
    }
}

assert_component!(ToastContent);
