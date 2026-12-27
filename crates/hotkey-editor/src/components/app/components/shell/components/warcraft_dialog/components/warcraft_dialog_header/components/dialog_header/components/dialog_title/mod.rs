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
pub fn DialogTitle(props: DialogTitleModel) -> Element {
    let DialogTitlePresentation { title, on_mount } = use_dialog_title(&props);
    rsx! {
        h2 {
            class: CLASS,
            onmounted: move |event| on_mount.call(event),
            {title}
        }
    }
}

assert_component!(DialogTitle);
