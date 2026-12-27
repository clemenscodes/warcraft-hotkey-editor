pub mod components;
mod model;
mod view;
pub use view::GainFigureView;

use super::stat_figure::StatFigure;
use components::active_stat_gain::ActiveStatGain;
use components::muted_stat_gain::MutedStatGain;
use dioxus::prelude::{Element, component, rsx};
use model::GainFigureModel;
use tw_macro::assert_component;

#[component]
pub fn GainFigure<Figure: StatFigure>(props: GainFigureModel<Figure>) -> Element {
    let value = props.value;
    let is_neutral = value.is_neutral();
    let text = value.display();
    if is_neutral {
        rsx! {
            MutedStatGain {
                text,
            }
        }
    } else {
        rsx! {
            ActiveStatGain {
                text,
            }
        }
    }
}

assert_component!(GainFigure);
