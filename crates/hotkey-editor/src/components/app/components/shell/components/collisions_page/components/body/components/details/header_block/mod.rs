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
pub fn HeaderBlock(props: HeaderBlockModel) -> Element {
    let HeaderBlockPresentation {
        name,
        unit_id,
        icon_url,
        count,
        meta_name,
    } = HeaderBlockPresentation::from(&props);
    rsx! {
        header {
            class: CLASS,
            SubjectUnit {
                unit_id,
                icon_url,
                name,
            }
            MetadataLine {
                name: meta_name,
                unit_id,
                count,
            }
        }
    }
}

assert_component!(HeaderBlock);
