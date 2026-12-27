pub mod components;
mod model;
mod presentation;
mod view;

pub use view::AttributesStatsView;
mod style;

use super::super::super::icon_frame_host::IconFrameHost;
use components::attribute_rows::AttributeRows;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AttributesStatsModel;
use presentation::AttributeFigures;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AttributesStats(props: AttributesStatsModel) -> Element {
    let Some(hero) = props.hero else {
        return rsx! {};
    };
    let AttributeFigures {
        icon_src,
        icon_alt,
        strength,
        strength_is_primary,
        agility,
        agility_is_primary,
        intelligence,
        intelligence_is_primary,
    } = AttributeFigures::from(&hero);
    rsx! {
        div {
            class: CLASS,
            IconFrameHost {
                src: icon_src,
                alt: icon_alt,
            }
            AttributeRows {
                strength,
                strength_is_primary,
                agility,
                agility_is_primary,
                intelligence,
                intelligence_is_primary,
            }
        }
    }
}

assert_component!(AttributesStats);
