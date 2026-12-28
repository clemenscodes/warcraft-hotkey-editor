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
pub fn SubjectUnit(props: SubjectUnitView) -> Element {
    let model = SubjectUnitModel::from(&props);
    let SubjectUnitPresentation {
        icon_source,
        icon_alternative,
        click_handler,
    } = use_subject_unit(&model);
    rsx! {
        button {
            class: CLASS,
            r#type: "button",
            onclick: click_handler,
            ConflictDetailUnitIcon {
                source: icon_source,
                alternative: icon_alternative,
            }
        }
    }
}

assert_component!(SubjectUnit);
