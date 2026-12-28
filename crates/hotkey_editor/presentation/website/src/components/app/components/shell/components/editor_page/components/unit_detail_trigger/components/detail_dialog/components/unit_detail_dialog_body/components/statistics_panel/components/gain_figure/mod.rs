pub mod components;
mod model;
mod view;
pub use view::GainFigureView;

use super::super::statistic::figure::NeutralFigure;
use components::active_statistic_gain::ActiveStatisticGain;
use components::muted_statistic_gain::MutedStatisticGain;
use dioxus::prelude::{Element, component, rsx};
use model::GainFigureModel;
use tw_macro::assert_component;

#[component]
pub fn GainFigure<Figure: NeutralFigure>(props: GainFigureView<Figure>) -> Element {
    let model = GainFigureModel::from(&props);
    let value = model.value;
    let neutral_state = value.neutral_state();
    let text = value.compose_figure_text();
    if neutral_state {
        rsx! {
            MutedStatisticGain {
                text,
            }
        }
    } else {
        rsx! {
            ActiveStatisticGain {
                text,
            }
        }
    }
}

assert_component!(GainFigure);
