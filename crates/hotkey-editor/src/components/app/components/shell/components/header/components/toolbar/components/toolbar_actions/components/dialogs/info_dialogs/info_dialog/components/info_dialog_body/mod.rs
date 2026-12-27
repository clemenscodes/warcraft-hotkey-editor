pub mod components;
mod model;
mod view;

pub use view::InfoDialogBodyView;
mod style;

use components::info_content::InfoContent;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoDialogBody(props: InfoDialogBodyModel) -> Element {
    let intro = props.intro;
    let caution = props.caution;
    rsx! {
        div {
            class: CLASS,
            InfoContent {
                intro,
                caution,
            }
        }
    }
}

assert_component!(InfoDialogBody);
