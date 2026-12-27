pub mod components;
mod model;
mod view;

pub use view::InfoContentView;
mod style;

use components::filename_text::FilenameText;
use components::info_warning::InfoWarning;
use components::introduction_line::IntroductionLine;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::InfoContentModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn InfoContent(props: InfoContentModel) -> Element {
    let intro = props.intro;
    let caution = props.caution;
    rsx! {
        div {
            class: CLASS,
            IntroductionLine {
                intro,
            }
            FilenameText {}
            InfoWarning {
                caution,
            }
        }
    }
}

assert_component!(InfoContent);
