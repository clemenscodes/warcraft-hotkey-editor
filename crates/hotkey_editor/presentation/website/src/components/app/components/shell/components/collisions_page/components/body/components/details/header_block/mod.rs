mod model;
mod presentation;
mod view;

pub use view::HeaderBlockView;
mod style;

use crate::components::app::components::shell::components::collisions_page::components::body::components::details::subject_unit::SubjectUnit;
use crate::components::app::components::shell::components::collisions_page::components::body::components::details::metadata_line::MetadataLine;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::HeaderBlockModel;
use presentation::HeaderBlockPresentation;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn HeaderBlock(props: HeaderBlockView) -> Element {
    let model = HeaderBlockModel::from(&props);
    let HeaderBlockPresentation {
        name,
        unit_identity,
        icon_address,
        count,
        metadata_name,
    } = HeaderBlockPresentation::from(&model);
    rsx! {
        header {
            class: CLASS,
            SubjectUnit {
                unit_identity,
                icon_address,
                name,
            }
            MetadataLine {
                name: metadata_name,
                unit_identity,
                count,
            }
        }
    }
}

assert_component!(HeaderBlock);
