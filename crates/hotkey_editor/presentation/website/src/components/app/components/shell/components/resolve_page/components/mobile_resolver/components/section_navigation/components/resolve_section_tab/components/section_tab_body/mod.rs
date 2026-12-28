pub mod components;
mod model;
mod presentation;
mod style;
mod view;

pub use view::SectionTabBodyView;

use components::resolve_section_tab_label::ResolveSectionTabLabel;
use components::section_count::SectionCount;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SectionTabBodyModel;
use presentation::SectionTabBodyPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn SectionTabBody(props: SectionTabBodyView) -> Element {
    let model = SectionTabBodyModel::from(&props);
    let SectionTabBodyPresentation {
        text,
        count,
        current_value,
        click_handler,
    } = SectionTabBodyPresentation::from(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            "aria-current": current_value,
            onclick: click_handler,
            ResolveSectionTabLabel {
                text,
            }
            SectionCount {
                count,
            }
        }
    }
}

assert_component!(SectionTabBody);
