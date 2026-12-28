pub mod components;
mod model;
mod presentation;
mod view;

pub use view::AttributesStatisticsView;
mod style;

use super::super::super::icon_frame_host::IconFrameHost;
use components::attribute_rows::AttributeRows;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AttributesStatisticsModel;
use presentation::AttributeFigures;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AttributesStatistics(props: AttributesStatisticsView) -> Element {
    let model = AttributesStatisticsModel::from(&props);
    let Some(hero) = model.hero else {
        return rsx! {};
    };
    let AttributeFigures {
        icon_source,
        icon_alternative,
        strength,
        strength_priority,
        agility,
        agility_priority,
        intelligence,
        intelligence_priority,
    } = AttributeFigures::from(&hero);
    rsx! {
        div {
            class: CLASS,
            IconFrameHost {
                source: icon_source,
                alternative: icon_alternative,
            }
            AttributeRows {
                strength,
                strength_priority,
                agility,
                agility_priority,
                intelligence,
                intelligence_priority,
            }
        }
    }
}

assert_component!(AttributesStatistics);
