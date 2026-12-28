mod model;
mod view;

pub use view::FightIconView;
mod style;
use crate::components::app::components::shell::components::framed_icon::{FramedIcon, IconRadius};
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::FightIconModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn FightIcon(props: FightIconView) -> Element {
    let model = FightIconModel::from(&props);
    let content = model.source.map(|source| {
        let source = Some(source);
        let alternative = model.alternative;
        rsx! {
            div {
                class: CLASS,
                FramedIcon {
                    source,
                    alternative,
                    radius: IconRadius::Card,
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

assert_component!(FightIcon);
