mod model;
mod view;

pub use view::StatisticIconImageView;
mod style;

use dioxus::prelude::{Element, component, dioxus_elements, rsx};
use model::StatisticIconImageModel;
use style::CLASS;
use tw_macro::assert_component;

#[component]
pub fn StatisticIconImage(props: StatisticIconImageView) -> Element {
    let model = StatisticIconImageModel::from(&props);
    let source = model.source;
    let alternative = model.alternative;
    rsx! {
        img {
            class: CLASS,
            src: source,
            alt: alternative,
        }
    }
}

assert_component!(StatisticIconImage);
