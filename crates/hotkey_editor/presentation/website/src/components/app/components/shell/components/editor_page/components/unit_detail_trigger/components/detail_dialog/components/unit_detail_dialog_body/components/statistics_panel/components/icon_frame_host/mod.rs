pub mod components;
mod model;
mod view;

pub use view::IconFrameHostView;
mod style;

use components::statistic_icon_frame::StatisticIconFrame;
use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::IconFrameHostModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn IconFrameHost(props: IconFrameHostView) -> Element {
    let model = IconFrameHostModel::from(&props);
    let source = model.source;
    let alternative = model.alternative;
    rsx! {
        div {
            class: CLASS,
            StatisticIconFrame {
                source,
                alternative,
            }
        }
    }
}

assert_component!(IconFrameHost);
