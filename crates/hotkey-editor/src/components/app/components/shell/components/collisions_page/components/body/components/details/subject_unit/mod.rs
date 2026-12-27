pub mod components;
mod model;
mod presentation;
mod view;

pub use view::SubjectUnitView;
mod style;
use components::conflict_detail_unit_icon::ConflictDetailUnitIcon;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::SubjectUnitModel;
use presentation::{SubjectUnitPresentation, use_subject_unit};
use style::CLASS;
use tw_macro::assert_component;
#[component]
pub fn SubjectUnit(props: SubjectUnitModel) -> Element {
    let SubjectUnitPresentation {
        icon_src,
        icon_alt,
        onclick,
    } = use_subject_unit(&props);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick,
            ConflictDetailUnitIcon {
                src: icon_src,
                alt: icon_alt,
            }
        }
    }
}

assert_component!(SubjectUnit);
