mod model;
mod view;

pub use view::FollowerIconView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FollowerIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FollowerIcon(props: FollowerIconView) -> Element {
    let model = FollowerIconModel::from(&props);
    let FollowerIconModel {
        source,
        alternative,
    } = model;
    rsx! {
        img {
            class: CLASS,
            src: source,
            alt: alternative,
            decoding: "async",
        }
    }
}

assert_component!(FollowerIcon);
