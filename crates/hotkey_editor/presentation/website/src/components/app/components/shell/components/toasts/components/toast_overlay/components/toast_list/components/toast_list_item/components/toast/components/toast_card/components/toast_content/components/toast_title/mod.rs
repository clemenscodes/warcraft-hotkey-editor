mod model;
mod view;

pub use view::ToastTitleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ToastTitleModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ToastTitle(props: ToastTitleView) -> Element {
    let model = ToastTitleModel::from(&props);
    let title = model.title;
    rsx! {
        div {
            class: CLASS,
            {title}
        }
    }
}

assert_component!(ToastTitle);
