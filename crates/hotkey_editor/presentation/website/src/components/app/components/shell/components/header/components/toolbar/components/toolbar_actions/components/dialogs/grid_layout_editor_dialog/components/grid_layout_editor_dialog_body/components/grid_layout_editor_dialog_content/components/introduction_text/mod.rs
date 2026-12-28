pub mod components;
mod presentation;
mod style;

use components::layout_introduction_line::LayoutIntroductionLine;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use presentation::compose_introduction_lines;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IntroductionText() -> Element {
    let lines = compose_introduction_lines();
    rsx! {
        div {
            class: CLASS,
            for entry in lines {
                LayoutIntroductionLine {
                    line: entry.line,
                }
            }
        }
    }
}

assert_component!(IntroductionText);
