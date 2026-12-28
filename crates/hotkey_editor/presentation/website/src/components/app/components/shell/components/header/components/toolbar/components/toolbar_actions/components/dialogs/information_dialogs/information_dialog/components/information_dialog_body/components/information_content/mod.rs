pub mod components;
mod model;
mod view;

pub use view::InformationContentView;
mod style;

use components::filename_text::FilenameText;
use components::information_warning::InformationWarning;
use components::introduction_line::IntroductionLine;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InformationContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InformationContent(props: InformationContentView) -> Element {
    let model = InformationContentModel::from(&props);
    let introduction = model.introduction;
    let caution = model.caution;
    rsx! {
        div {
            class: CLASS,
            IntroductionLine {
                introduction,
            }
            FilenameText {}
            InformationWarning {
                caution,
            }
        }
    }
}

assert_component!(InformationContent);
