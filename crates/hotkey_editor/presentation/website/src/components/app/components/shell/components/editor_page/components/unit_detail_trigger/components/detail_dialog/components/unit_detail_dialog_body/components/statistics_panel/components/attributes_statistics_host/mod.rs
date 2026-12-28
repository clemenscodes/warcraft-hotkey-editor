pub mod components;
mod model;
mod view;

pub use view::AttributesStatisticsHostView;
mod style;

use components::attributes_statistics::AttributesStatistics;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::AttributesStatisticsHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn AttributesStatisticsHost(props: AttributesStatisticsHostView) -> Element {
    let model = AttributesStatisticsHostModel::from(&props);
    let hero = model.hero;
    rsx! {
        div {
            class: CLASS,
            AttributesStatistics {
                hero,
            }
        }
    }
}

assert_component!(AttributesStatisticsHost);
