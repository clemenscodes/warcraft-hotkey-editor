mod model;
mod view;

pub use view::ConflictAbilityIconView;
mod style;
use crate::components::app::components::shell::components::framed_icon::{FramedIcon, IconRadius};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::ConflictAbilityIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn ConflictAbilityIcon(props: ConflictAbilityIconView) -> Element {
    let model = ConflictAbilityIconModel::from(&props);
    let content = model.source.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        let radius = IconRadius::Tile;
        rsx! {
            div {
                class: CLASS,
                FramedIcon {
                    source,
                    alternative,
                    radius,
                    hover_glow: true,
                    placeholder: false,
                }
            }
        }
    });
    rsx! {
        {content}
    }
}

assert_component!(ConflictAbilityIcon);
