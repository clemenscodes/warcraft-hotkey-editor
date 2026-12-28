mod model;
mod presentation;
mod view;

pub use view::DialogTitleView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::DialogTitleModel;
use presentation::{DialogTitlePresentation, use_dialog_title};
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn DialogTitle(props: DialogTitleView) -> Element {
    let model = DialogTitleModel::from(&props);
    let DialogTitlePresentation {
        title,
        mount_handler,
    } = use_dialog_title(&model);
    rsx! {
        h2 {
            class: CLASS,
            onmounted: move |event| mount_handler.call(event),
            {title}
        }
    }
}

assert_component!(DialogTitle);
