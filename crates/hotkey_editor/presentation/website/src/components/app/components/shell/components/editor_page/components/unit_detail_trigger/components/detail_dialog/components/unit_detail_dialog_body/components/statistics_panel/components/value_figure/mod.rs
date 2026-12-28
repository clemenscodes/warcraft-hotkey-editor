pub mod components;
mod model;
mod view;
pub use view::ValueFigureView;

use super::super::statistic::figure::StatisticFigure;
use components::active_statistic_value::ActiveStatisticValue;
use dioxus::prelude::{Element, component, rsx};
use model::ValueFigureModel;
use tw_macro::assert_component;

#[component]
pub fn ValueFigure<Figure: StatisticFigure>(props: ValueFigureView<Figure>) -> Element {
    let model = ValueFigureModel::from(&props);
    let value = model.value;
    let text = value.compose_figure_text();
    rsx! {
        ActiveStatisticValue {
            text,
        }
    }
}

assert_component!(ValueFigure);
