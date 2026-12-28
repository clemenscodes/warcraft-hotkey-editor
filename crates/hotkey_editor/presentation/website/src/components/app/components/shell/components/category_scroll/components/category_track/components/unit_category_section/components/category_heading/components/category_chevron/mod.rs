mod model;
mod presentation;
mod view;

pub use view::CategoryChevronView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::CategoryChevronModel;
use presentation::CategoryChevronPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn CategoryChevron(props: CategoryChevronView) -> Element {
    let model = CategoryChevronModel::from(&props);
    let CategoryChevronPresentation { icon } = CategoryChevronPresentation::from(&model);
    rsx! {
        span {
            class: CLASS,
            dangerous_inner_html: icon,
        }
    }
}

assert_component!(CategoryChevron);
