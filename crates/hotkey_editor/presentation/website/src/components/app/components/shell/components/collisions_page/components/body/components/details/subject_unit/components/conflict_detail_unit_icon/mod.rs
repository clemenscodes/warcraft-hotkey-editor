mod model;
mod view;

pub use view::ConflictDetailUnitIconView;
mod style;
use crate::components::app::components::shell::components::framed_icon::{FramedIcon, IconRadius};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictDetailUnitIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictDetailUnitIcon(props: ConflictDetailUnitIconView) -> Element {
    let model = ConflictDetailUnitIconModel::from(&props);
    let content = model.source.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        let radius = IconRadius::Control;
        rsx! {
            div {
                class: CLASS,
                FramedIcon {
                    source,
                    alternative,
                    radius,
                    hover_glow: false,
                    placeholder: false,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(ConflictDetailUnitIcon);
