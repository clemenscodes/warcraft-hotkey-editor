pub mod components;
mod model;
mod view;
pub use view::ValueFigureView;

use super::stat_figure::StatFigure;
use components::active_stat_value::ActiveStatValue;
use components::muted_stat_value::MutedStatValue;
use dioxus::prelude::{Element, component, rsx};
use model::ValueFigureModel;
use tw_macro::assert_component;

#[component]
pub fn ValueFigure<Figure: StatFigure>(props: ValueFigureModel<Figure>) -> Element {
    let value = props.value;
    let is_neutral = value.is_neutral();
    let text = value.display();
    if is_neutral {
        rsx! {
            MutedStatValue {
                text,
            }
        }
    } else {
        rsx! {
            ActiveStatValue {
                text,
            }
        }
    }
}

assert_component!(ValueFigure);
