pub mod components;
mod model;
mod view;

pub use view::InformationDialogBodyView;
mod style;

use components::information_content::InformationContent;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InformationDialogBodyModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InformationDialogBody(props: InformationDialogBodyView) -> Element {
    let model = InformationDialogBodyModel::from(&props);
    let introduction = model.introduction;
    let caution = model.caution;
    rsx! {
        div {
            class: CLASS,
            InformationContent {
                introduction,
                caution,
            }
        }
    }
}

assert_component!(InformationDialogBody);
