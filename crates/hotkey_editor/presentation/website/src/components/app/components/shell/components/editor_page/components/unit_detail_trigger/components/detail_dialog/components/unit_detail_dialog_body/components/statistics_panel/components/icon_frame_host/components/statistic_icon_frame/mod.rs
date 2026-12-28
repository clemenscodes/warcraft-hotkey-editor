pub mod components;
mod model;
mod view;

pub use view::StatisticIconFrameView;
mod style;

use components::statistic_icon_image::StatisticIconImage;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatisticIconFrameModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatisticIconFrame(props: StatisticIconFrameView) -> Element {
    let model = StatisticIconFrameModel::from(&props);
    let source = model.source;
    let alternative = model.alternative;
    rsx! {
        div {
            class: CLASS,
            StatisticIconImage {
                source,
                alternative,
            }
        }
    }
}

assert_component!(StatisticIconFrame);
