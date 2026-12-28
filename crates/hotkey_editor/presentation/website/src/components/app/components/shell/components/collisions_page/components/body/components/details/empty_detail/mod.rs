mod model;
mod style;
mod view;

pub use view::EmptyDetailView;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::EmptyDetailModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn EmptyDetail(props: EmptyDetailView) -> Element {
    let model = EmptyDetailModel::from(&props);
    rsx! {
        div {
            class: CLASS,
            p {


                {model.prompt}
            }
        }
    }
}

assert_component!(EmptyDetail);
